//! Aufschlüsselung, was auf der Platte liegt: Blobs nach Art (fertige Streams, unvollständige, SD-Blobs, lose Blobs)
//! und die übrigen Ordner und Dateien des Nodes. Wird nur auf Abruf berechnet und 60 s gemerkt. Bei sehr vielen Blobs
//! kommt sie aus dem Blob-Index statt aus dem Ordner.

use std::collections::HashSet;
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[derive(Default, Clone, Debug, PartialEq)]
pub struct Slice {
    pub key: &'static str,
    pub bytes: u64,
    pub count: u64,
}

static CACHE: Mutex<Option<(Instant, String)>> = Mutex::new(None);

fn dir_files(dir: &str) -> (u64, u64) {
    let (mut b, mut n) = (0, 0);
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            if let Ok(m) = e.metadata() {
                if m.is_file() {
                    b += m.len();
                    n += 1;
                }
            }
        }
    }
    (b, n)
}

/// Ordnet eine Blob-Datei ein. Reihenfolge der Vorrangs: SD-Blob, fertiger Stream, unvollständiger Stream, sonst lose.
/// Mengen aus rohen 48-Byte-Hashes: bei hunderttausenden Blobs ein Drittel des Speichers gegenüber Text.
pub type HSet = HashSet<[u8; 48]>;

pub fn classify<'a>(name: &str, sd: &HSet, done: &HSet, part: &HSet) -> &'a str {
    let Some(h) = crate::streams::h48(name) else { return "loose" };
    if sd.contains(&h) {
        "sd"
    } else if done.contains(&h) {
        "done"
    } else if part.contains(&h) {
        "part"
    } else {
        "loose"
    }
}

fn sets() -> (HSet, HSet, HSet) {
    let mut sd = HashSet::new();
    let mut done = HashSet::new();
    let mut part = HashSet::new();
    for i in crate::streams::all() {
        if let Some(h) = crate::streams::h48(&i.sd_hash) {
            sd.insert(h);
        }
        if let Some(m) = crate::streams::meta(&i.sd_hash) {
            let complete = i.complete();
            for (h, _) in m.blobs.iter() {
                if complete {
                    done.insert(*h);
                } else {
                    part.insert(*h);
                }
            }
        }
    }
    (sd, done, part)
}

/// Bytes und Anzahl je Art.
type Kinds = [(&'static str, u64, u64); 4];
const KINDS: Kinds = [("done", 0, 0), ("part", 0, 0), ("sd", 0, 0), ("loose", 0, 0)];

fn put(s: &mut Kinds, kind: &str, bytes: u64) {
    if let Some(x) = s.iter_mut().find(|x| x.0 == kind) {
        x.1 += bytes;
        x.2 += 1;
    }
}

/// Aus dem Ordner: jede Datei einmal ansehen.
fn from_folder() -> Kinds {
    let (sd, done, part) = sets();
    // Blobs, die zu einem fertigen Stream gehören, zählen auch dann als fertig, wenn ein unvollständiger Stream sie teilt.
    let mut s = KINDS;
    for e in crate::shelf::entries() {
        let Some(name) = e.file_name().to_str().map(|x| x.to_string()) else { continue };
        let Ok(m) = e.metadata() else { continue };
        if m.is_file() {
            put(&mut s, classify(&name, &sd, &done, &part), m.len());
        }
    }
    s
}

/// Dasselbe aus dem Blob-Index, ohne eine Datei anzusehen. `None`, solange er nicht aktiv ist.
fn from_index() -> Option<Kinds> {
    use crate::blobindex::{active, each, k128};
    if !active() {
        return None;
    }
    // Sortierte Kürzel statt Mengen aus ganzen Hashes: ein Bruchteil des Speichers
    let (mut sd, mut done, mut part) = (Vec::new(), Vec::new(), Vec::new());
    for i in crate::streams::all() {
        sd.extend(crate::streams::h48(&i.sd_hash).map(|h| k128(&h)));
        if let Some(m) = crate::streams::meta(&i.sd_hash) {
            let to = if i.complete() { &mut done } else { &mut part };
            to.extend(m.blobs.iter().map(|(h, _)| k128(h)));
        }
    }
    [&mut sd, &mut done, &mut part].into_iter().for_each(|v| v.sort_unstable());
    let mut s = KINDS;
    each(|k, size| put(&mut s, kind_of(k, &sd, &done, &part), size as u64)).then_some(s)
}

/// Wie `classify`, mit Kürzeln in sortierten Listen.
fn kind_of(k: u128, sd: &[u128], done: &[u128], part: &[u128]) -> &'static str {
    let has = |v: &[u128]| v.binary_search(&k).is_ok();
    if has(sd) {
        "sd"
    } else if has(done) {
        "done"
    } else if has(part) {
        "part"
    } else {
        "loose"
    }
}

fn compute() -> Vec<Slice> {
    let s = from_index().unwrap_or_else(from_folder);
    let mut out: Vec<Slice> = s.iter().map(|x| Slice { key: x.0, bytes: x.1, count: x.2 }).collect();
    for (key, dir) in [("export", "export"), ("uploads", "uploads"), ("geo", "geo"), ("streams", "streams")] {
        let (b, n) = dir_files(dir);
        out.push(Slice { key, bytes: b, count: n });
    }
    let hdr = std::fs::metadata("headers.dat").map(|m| m.len()).unwrap_or(0);
    out.push(Slice { key: "headers", bytes: hdr, count: if hdr > 0 { 1 } else { 0 } });
    // Übrige Listen und Einstellungen im Arbeitsordner
    let (mut ob, mut on) = (0u64, 0u64);
    if let Ok(rd) = std::fs::read_dir(".") {
        for e in rd.flatten() {
            if let Ok(m) = e.metadata() {
                if m.is_file() && e.file_name().to_str() != Some("headers.dat") {
                    ob += m.len();
                    on += 1;
                }
            }
        }
    }
    out.push(Slice { key: "state", bytes: ob, count: on });
    out
}

fn is_blob_name(n: &str) -> bool {
    n.len() == 96 && n.bytes().all(|c| c.is_ascii_hexdigit())
}

/// Liste der losen Blobs (größte zuerst, höchstens `limit`), mit Kennzeichen „vom Reflector“.
pub fn loose_json(limit: usize) -> String {
    let (sd, done, part) = sets();
    let refl = crate::reflector_run::reflected_set();
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let mut v: Vec<(String, u64, u64, bool)> = Vec::new();
    let (mut total, mut rb, mut rn) = (0u64, 0u64, 0u64);
    for e in crate::shelf::entries() {
        let Some(name) = e.file_name().to_str().map(|x| x.to_string()) else { continue };
        if !is_blob_name(&name) {
            continue;
        }
        let Ok(m) = e.metadata() else { continue };
        if !m.is_file() || classify(&name, &sd, &done, &part) != "loose" {
            continue;
        }
        let age = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| now.saturating_sub(d.as_secs())).unwrap_or(0);
        let r = refl.contains(&name);
        total += m.len();
        if r {
            rb += m.len();
            rn += 1;
        }
        v.push((name, m.len(), age, r));
    }
    let count = v.len();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    let items: Vec<String> = v.iter().take(limit).map(|(h, s, a, r)| format!("{{\"h\":\"{h}\",\"size\":{s},\"age\":{a},\"r\":{r}}}")).collect();
    format!("{{\"ok\":true,\"count\":{count},\"bytes\":{total},\"reflected\":{rn},\"reflected_bytes\":{rb},\"items\":[{}]}}", items.join(","))
}

/// Löscht lose Blobs. `only`: genau diese Hashes (die trotzdem noch „lose“ sein müssen); sonst alle losen,
/// bei `keep_reflected` ohne die vom Reflector. Gibt (Anzahl, Bytes) zurück.
pub fn loose_delete(only: Option<&[String]>, keep_reflected: bool) -> (usize, u64) {
    let (sd, done, part) = sets();
    let refl = crate::reflector_run::reflected_set();
    let want: Option<HashSet<&String>> = only.map(|o| o.iter().collect());
    let (mut n, mut bytes) = (0usize, 0u64);
    let mut gone: Vec<String> = Vec::new();
    for e in crate::shelf::entries() {
        let Some(name) = e.file_name().to_str().map(|x| x.to_string()) else { continue };
        if !is_blob_name(&name) {
            continue;
        }
        if let Some(w) = &want {
            if !w.contains(&name) {
                continue;
            }
        }
        if classify(&name, &sd, &done, &part) != "loose" || (keep_reflected && refl.contains(&name)) {
            continue;
        }
        let Ok(m) = e.metadata() else { continue };
        if m.is_file() && std::fs::remove_file(e.path()).is_ok() {
            crate::blobindex::removed(&name);
            n += 1;
            bytes += m.len();
            gone.push(name);
        }
    }
    crate::reflector_run::unreflect(&gone);
    for h in &gone {
        crate::blobtrack::forget(h);
    }
    if let Ok(mut g) = CACHE.lock() {
        *g = None;
    }
    crate::network::Network::used_invalidate();
    (n, bytes)
}

pub fn to_json(slices: &[Slice]) -> String {
    let total: u64 = slices.iter().map(|s| s.bytes).sum();
    let items: Vec<String> = slices.iter().map(|s| format!("{{\"k\":\"{}\",\"bytes\":{},\"count\":{}}}", s.key, s.bytes, s.count)).collect();
    format!("{{\"ok\":true,\"total\":{total},\"items\":[{}]}}", items.join(","))
}

pub fn json() -> String {
    if let Ok(g) = CACHE.lock() {
        if let Some((t, s)) = g.as_ref() {
            if t.elapsed() < Duration::from_secs(60) {
                return s.clone();
            }
        }
    }
    let s = to_json(&compute());
    if let Ok(mut g) = CACHE.lock() {
        *g = Some((Instant::now(), s.clone()));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(c: char) -> String {
        std::iter::repeat(c).take(96).collect()
    }

    fn set(v: &[char]) -> HSet {
        v.iter().map(|c| crate::streams::h48(&name(*c)).unwrap()).collect()
    }

    #[test]
    fn einordnung_nach_vorrang() {
        let sd = set(&['1']);
        let done = set(&['a', '1']);
        let part = set(&['b', 'a']);
        assert_eq!(classify(&name('1'), &sd, &done, &part), "sd");
        assert_eq!(classify(&name('a'), &sd, &done, &part), "done");
        assert_eq!(classify(&name('b'), &sd, &done, &part), "part");
        assert_eq!(classify(&name('c'), &sd, &done, &part), "loose");
        assert_eq!(classify("kein-hash", &sd, &done, &part), "loose");
    }

    /// Mit Kürzeln aus dem Blob-Index kommt für jeden Blob dieselbe Art heraus wie mit den Dateinamen.
    #[test]
    fn index_und_ordner_ordnen_gleich_ein() {
        let (a, b, c) = (['1', '2'], ['a', '1', 'd'], ['b', 'a', 'e']);
        let short = |v: &[char]| {
            let mut l: Vec<u128> = v.iter().map(|x| crate::blobindex::k128(&crate::streams::h48(&name(*x)).unwrap())).collect();
            l.sort_unstable();
            l
        };
        let (sd, done, part) = (short(&a), short(&b), short(&c));
        for x in "0123456789abcdef".chars() {
            let k = crate::blobindex::k128(&crate::streams::h48(&name(x)).unwrap());
            assert_eq!(kind_of(k, &sd, &done, &part), classify(&name(x), &set(&a), &set(&b), &set(&c)), "{x}");
        }
    }

    #[test]
    fn json_summe() {
        let j = to_json(&[Slice { key: "done", bytes: 10, count: 2 }, Slice { key: "geo", bytes: 5, count: 1 }]);
        assert_eq!(j, "{\"ok\":true,\"total\":15,\"items\":[{\"k\":\"done\",\"bytes\":10,\"count\":2},{\"k\":\"geo\",\"bytes\":5,\"count\":1}]}");
    }
}
