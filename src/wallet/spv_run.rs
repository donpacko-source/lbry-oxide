//! Header-Kette auf der Platte (headers.dat, 112 Byte je Block) und ihre Prüfung.
//! Bis zum letzten Checkpoint wird je 1000er-Block der Hash geprüft, danach jeder Header einzeln
//! (Verknüpfung, Schwierigkeit, Arbeitsnachweis). Der Hub liefert nur die Rohdaten.

use crate::spv::{self, Params, CHUNK, HEADER_SIZE};
use std::io::{Read, Seek, SeekFrom, Write};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

pub trait HeaderSource {
    fn headers(&mut self, start: usize, count: usize) -> Result<Vec<u8>, String>;
    /// Höhe des neuesten Blocks laut Quelle.
    fn tip_height(&mut self) -> Result<usize, String>;
}

pub struct Store {
    pub path: String,
}

static IO: Mutex<()> = Mutex::new(());

impl Store {
    pub fn new(path: &str) -> Store {
        Store { path: path.to_string() }
    }

    pub fn len(&self) -> usize {
        let _g = IO.lock().unwrap_or_else(|e| e.into_inner());
        std::fs::metadata(&self.path).map(|m| m.len() as usize / HEADER_SIZE).unwrap_or(0)
    }

    pub fn get(&self, height: usize) -> Option<[u8; HEADER_SIZE]> {
        let _g = IO.lock().unwrap_or_else(|e| e.into_inner());
        let mut f = std::fs::File::open(&self.path).ok()?;
        f.seek(SeekFrom::Start((height * HEADER_SIZE) as u64)).ok()?;
        let mut b = [0u8; HEADER_SIZE];
        f.read_exact(&mut b).ok()?;
        Some(b)
    }

    fn append(&self, data: &[u8]) -> Result<(), String> {
        let _g = IO.lock().unwrap_or_else(|e| e.into_inner());
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&self.path).map_err(|e| format!("Header-Datei: {e}"))?;
        f.write_all(data).map_err(|e| format!("Header-Datei schreiben: {e}"))?;
        f.sync_data().map_err(|e| format!("Header-Datei: {e}"))
    }

    fn truncate(&self, n: usize) -> Result<(), String> {
        let _g = IO.lock().unwrap_or_else(|e| e.into_inner());
        let f = std::fs::OpenOptions::new().write(true).create(true).truncate(false).open(&self.path).map_err(|e| format!("Header-Datei: {e}"))?;
        f.set_len((n * HEADER_SIZE) as u64).map_err(|e| format!("Header-Datei kürzen: {e}"))
    }
}

#[derive(Debug)]
pub struct SyncReport {
    pub added: usize,
    pub height: Option<usize>, // neuester gespeicherter Block
    pub tip: usize,
    pub reorg: usize, // wie viele Blöcke zurückgesetzt wurden
}

const BATCH: usize = 2000;
const REORG_STEP: usize = 50;
const MAX_REORG: usize = 200;

/// Holt neue Header und prüft sie. Bei Fehler bleibt der bisher geprüfte Teil unverändert.
pub fn sync(store: &Store, p: &Params, src: &mut dyn HeaderSource, progress: &mut dyn FnMut(usize)) -> Result<SyncReport, String> {
    let cp_until = p.checkpointed_until();
    let tip = src.tip_height()?;
    let mut n = store.len();
    if n < cp_until && n % CHUNK != 0 {
        n = n / CHUNK * CHUNK; // angefangenen Block verwerfen
        store.truncate(n)?;
    }
    let mut added = 0;
    let mut reorg = 0;
    while n <= tip {
        let want = BATCH.min(tip + 1 - n);
        let raw = src.headers(n, want)?;
        if raw.is_empty() {
            break;
        }
        if raw.len() % HEADER_SIZE != 0 {
            return Err("Hub lieferte Header mit falscher Länge".into());
        }
        let cnt = raw.len() / HEADER_SIZE;
        let mut ok_headers = 0usize; // Anzahl geprüfter Header am Anfang dieser Antwort
        let mut link_fail = false;
        // 1) Checkpoint-Bereich: nur vollständige 1000er-Blöcke
        let mut i = 0usize;
        while n + i < cp_until && i + CHUNK <= cnt && (n + i) % CHUNK == 0 {
            spv::check_chunk(p, (n + i) / CHUNK, &raw[i * HEADER_SIZE..(i + CHUNK) * HEADER_SIZE])?;
            i += CHUNK;
        }
        ok_headers += i;
        // 2) danach jeder Header einzeln
        if n + i >= cp_until && i < cnt {
            let h0 = n + i;
            // Header an absoluter Höhe: aus dieser Antwort (ab n) oder aus der Datei
            let hdr = |h: usize| -> Option<[u8; HEADER_SIZE]> {
                if h >= n { raw.get((h - n) * HEADER_SIZE..(h - n + 1) * HEADER_SIZE).map(|s| s.try_into().unwrap()) } else { store.get(h) }
            };
            let mut prev = if h0 >= 1 { hdr(h0 - 1) } else { None };
            let mut prevprev = if h0 >= 2 { hdr(h0 - 2) } else { None };
            if h0 >= 1 && prev.is_none() {
                return Err("Vorgänger-Header fehlt in der Datei".into());
            }
            let mut j = i;
            while j < cnt {
                let cur = &raw[j * HEADER_SIZE..(j + 1) * HEADER_SIZE];
                if let Err(e) = spv::check_header(p, cur, prev.as_ref().map(|x| &x[..]), prevprev.as_ref().map(|x| &x[..])) {
                    if j == i && h0 > 0 && e.contains("Verknüpfung") {
                        link_fail = true;
                        break;
                    }
                    return Err(format!("Block {}: {}", n + j, e));
                }
                prevprev = prev;
                prev = Some(cur.try_into().unwrap());
                j += 1;
            }
            ok_headers = j;
        }
        if link_fail {
            // Kette des Hubs passt nicht an unser Ende: Reorganisation, ein Stück zurück
            if n == 0 || n <= cp_until || reorg + REORG_STEP > MAX_REORG {
                return Err("Kette des Hubs passt nicht zu unseren Headern (Reorganisation zu tief)".into());
            }
            let back = REORG_STEP.min(n - cp_until);
            n -= back;
            reorg += back;
            store.truncate(n)?;
            continue;
        }
        if ok_headers == 0 {
            if n < cp_until && cnt > 0 {
                return Err(format!("Hub liefert weniger als {CHUNK} Header je Anfrage, Checkpoints nicht prüfbar"));
            }
            break;
        }
        store.append(&raw[..ok_headers * HEADER_SIZE])?;
        n += ok_headers;
        added += ok_headers;
        progress(n);
    }
    Ok(SyncReport { added, height: if n > 0 { Some(n - 1) } else { None }, tip, reorg })
}

// ------------------------------------------------------------------ Laufender Zustand
pub struct Status {
    pub enabled: bool,
    pub syncing: bool,
    pub height: Option<usize>,
    pub tip: usize,
    pub error: String,
    pub last_ok: Option<Instant>,
    pub tip_time: Option<u32>,
}

static ST: OnceLock<Mutex<Status>> = OnceLock::new();

fn st() -> std::sync::MutexGuard<'static, Status> {
    ST.get_or_init(|| Mutex::new(Status { enabled: false, syncing: false, height: None, tip: 0, error: String::new(), last_ok: None, tip_time: None })).lock().unwrap_or_else(|e| e.into_inner())
}

pub fn file() -> String {
    std::env::var("LBRY_HEADERS_FILE").unwrap_or_else(|_| "headers.dat".to_string())
}

pub fn store() -> Store {
    Store::new(&file())
}

pub fn params() -> &'static Params {
    static P: OnceLock<Params> = OnceLock::new();
    P.get_or_init(Params::mainnet)
}

/// Ein Durchlauf gegen den Hub (blockiert, kann bei der ersten Synchronisierung Minuten dauern).
pub fn sync_once() {
    {
        let mut s = st();
        if s.syncing {
            return;
        }
        s.syncing = true;
        s.enabled = true;
    }
    let store = store();
    let res = crate::hub::spv_sync(&store, params(), &mut |n| {
        let mut s = st();
        s.height = Some(n - 1);
    });
    let mut s = st();
    s.syncing = false;
    match res {
        Ok(r) => {
            s.height = r.height;
            s.tip = r.tip;
            s.error.clear();
            s.last_ok = Some(Instant::now());
            s.tip_time = r.height.and_then(|h| store.get(h)).map(|x| spv::time(&x));
            if r.added > 0 {
                println!("spv: {} neue Header geprüft, Höhe {:?} (Hub: {}), zurückgesetzt {}", r.added, r.height, r.tip, r.reorg);
            }
        }
        Err(e) => {
            s.error = e.clone();
            println!("spv: Synchronisierung fehlgeschlagen: {e}");
        }
    }
}

pub fn start() {
    if std::env::var("LBRY_SPV").map(|v| v == "0").unwrap_or(false) {
        return;
    }
    st().enabled = true;
    st().height = store().len().checked_sub(1);
    crate::thr::spawn(|| loop {
        sync_once();
        crate::resources::sleep_aligned(120);
    });
}

/// Netz-Hashrate (Hashes pro Sekunde) aus aufeinanderfolgenden Headern: Summe der Arbeit (2^256 / (Ziel+1)) geteilt durch die Zeitspanne.
pub fn hashrate_of(headers: &[[u8; HEADER_SIZE]]) -> Option<f64> {
    if headers.len() < 10 {
        return None;
    }
    let mut work = 0.0f64;
    for h in &headers[1..] {
        let (t, neg, over) = crate::spv::from_compact(crate::spv::bits(h));
        if neg || over {
            return None;
        }
        let tf = t.iter().fold(0.0f64, |a, b| a * 256.0 + *b as f64);
        work += 2f64.powi(256) / (tf + 1.0);
    }
    let first = crate::spv::time(&headers[0]) as f64;
    let last = crate::spv::time(&headers[headers.len() - 1]) as f64;
    let span = (last - first).max(1.0);
    let r = work / span;
    if r.is_finite() && r > 0.0 {
        Some(r)
    } else {
        None
    }
}

/// Hashrate der letzten 100 Blöcke aus der eigenen, geprüften Header-Datei.
pub fn hashrate_json() -> String {
    let store = store();
    let n = store.len();
    if n < 110 {
        return "{\"ok\":false}".to_string();
    }
    let hs: Vec<[u8; HEADER_SIZE]> = (n - 100..n).filter_map(|i| store.get(i)).collect();
    match hashrate_of(&hs) {
        Some(r) => format!("{{\"ok\":true,\"hashrate\":{:.0},\"height\":{},\"blocks\":{}}}", r, n - 1, hs.len()),
        None => "{\"ok\":false}".to_string(),
    }
}

pub fn status_json() -> String {
    let s = st();
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let tip_age = s.tip_time.map(|t| now.saturating_sub(t as u64) as i64).unwrap_or(-1);
    format!(
        "{{\"ok\":true,\"enabled\":{},\"syncing\":{},\"height\":{},\"hub_tip\":{},\"checkpointed_until\":{},\"tip_age\":{},\"error\":{},\"last_ok_ago\":{}}}",
        s.enabled,
        s.syncing,
        s.height.map(|h| h as i64).unwrap_or(-1),
        s.tip,
        params().checkpointed_until(),
        tip_age,
        crate::stats::json_str(&s.error),
        s.last_ok.map(|t| t.elapsed().as_secs() as i64).unwrap_or(-1)
    )
}

/// Ergebnis einer Beweisprüfung.
#[derive(Debug, PartialEq)]
pub enum Proof {
    /// Transaktion steckt im geprüften Block; Bestätigungen laut eigener Kette.
    Verified(usize),
    /// Header dazu noch nicht geladen.
    NoHeader,
}

/// Prüft einen Merkle-Beweis gegen den eigenen Header an `height`.
pub fn check_proof(store: &Store, txid: &str, raw_len: usize, height: usize, pos: u64, branch_hex: &[String]) -> Result<Proof, String> {
    if raw_len == 64 {
        return Err("Transaktion mit genau 64 Byte kann mit einem inneren Knoten verwechselt werden".into());
    }
    let Some(header) = store.get(height) else { return Ok(Proof::NoHeader) };
    // Leitungs-Reihenfolge, wie auch die Wurzel im Header
    let mut branch = Vec::new();
    for b in branch_hex {
        let mut v = crate::claim::from_hex(b)?;
        if v.len() != 32 {
            return Err("Merkle-Zweig hat falsche Länge".into());
        }
        v.reverse();
        let mut a = [0u8; 32];
        a.copy_from_slice(&v);
        branch.push(a);
    }
    if branch.len() > 40 {
        return Err("Merkle-Zweig zu lang".into());
    }
    let root = spv::merkle_root_from_branch(crate::tx::txid_bytes(txid)?, pos, &branch);
    if root != spv::merkle_root(&header) {
        return Err("Merkle-Beweis passt nicht zum Block (Hub lügt oder Fehler)".into());
    }
    Ok(Proof::Verified(store.len().saturating_sub(height)))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::claim::sha256d;

    /// Test-Parameter: sehr leichtes Ziel, damit das Schürfen im Test schnell geht.
    pub fn easy_params(cps: Vec<[u8; 32]>, genesis: [u8; 32]) -> Params {
        Params { pow_limit: spv::from_compact(0x200fffff).0, genesis_hash: genesis, timespan: 150, checkpoints: cps }
    }

    pub fn mine(p: &Params, prev: Option<&[u8]>, prevprev: Option<&[u8]>, time: u32, merkle: [u8; 32]) -> Vec<u8> {
        let bits = match prev {
            None => 0x200fffff,
            Some(pv) => p.next_bits(spv::bits(pv), spv::time(pv) as i64, prevprev.map(spv::time).unwrap_or_else(|| spv::time(pv)) as i64),
        };
        let mut h = Vec::new();
        h.extend_from_slice(&1i32.to_le_bytes());
        h.extend_from_slice(&prev.map(spv::block_hash).unwrap_or([0; 32]));
        h.extend_from_slice(&merkle);
        h.extend_from_slice(&[7u8; 32]);
        h.extend_from_slice(&time.to_le_bytes());
        h.extend_from_slice(&bits.to_le_bytes());
        h.extend_from_slice(&0u32.to_le_bytes());
        let target = spv::from_compact(bits).0;
        for nonce in 0u32.. {
            h[108..112].copy_from_slice(&nonce.to_le_bytes());
            if spv::pow_hash(&h) <= target {
                return h;
            }
        }
        unreachable!()
    }

    pub fn chain(n: usize, spacing: u32) -> (Params, Vec<Vec<u8>>) {
        let mut p = easy_params(vec![], [0; 32]);
        let mut hs: Vec<Vec<u8>> = Vec::new();
        for i in 0..n {
            let h = mine(&p, hs.last().map(|x| &x[..]), if i > 1 { Some(&hs[i - 2][..]) } else { None }, 1_000_000 + i as u32 * spacing, sha256d(&(i as u32).to_le_bytes()));
            if i == 0 {
                p.genesis_hash = spv::block_hash(&h);
            }
            hs.push(h);
        }
        (p, hs)
    }

    struct Fake {
        hs: Vec<Vec<u8>>,
        calls: usize,
    }
    impl HeaderSource for Fake {
        fn headers(&mut self, start: usize, count: usize) -> Result<Vec<u8>, String> {
            self.calls += 1;
            let end = (start + count).min(self.hs.len());
            Ok(self.hs[start.min(end)..end].concat())
        }
        fn tip_height(&mut self) -> Result<usize, String> {
            Ok(self.hs.len() - 1)
        }
    }

    fn tmp(name: &str) -> Store {
        let dir = std::env::temp_dir().join(format!("spv-{}-{}", name, std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Store::new(dir.join("h.dat").to_str().unwrap())
    }

    #[test]
    #[ignore]
    fn tempo_der_pruefung() {
        let (p, hs) = chain(300, 150);
        let t = std::time::Instant::now();
        let mut n = 0;
        for _ in 0..200 {
            for i in 2..300 {
                spv::check_header(&p, &hs[i], Some(&hs[i - 1]), Some(&hs[i - 2])).unwrap();
                n += 1;
            }
        }
        println!("{} Header in {:?} = {:?} je Header", n, t.elapsed(), t.elapsed() / n);
    }

    #[test]
    fn kette_ohne_checkpoints_vollstaendig_geprueft() {
        let (p, hs) = chain(60, 150);
        let store = tmp("a");
        let mut src = Fake { hs: hs.clone(), calls: 0 };
        let r = sync(&store, &p, &mut src, &mut |_| {}).unwrap();
        assert_eq!((r.added, r.height, r.tip), (60, Some(59), 59));
        assert_eq!(store.len(), 60);
        assert_eq!(&store.get(17).unwrap()[..], &hs[17][..]);
        // nichts Neues
        assert_eq!(sync(&store, &p, &mut src, &mut |_| {}).unwrap().added, 0);
        // Kette wächst
        let mut longer = hs.clone();
        for i in 60..70 {
            let h = mine(&p, Some(&longer[i - 1]), Some(&longer[i - 2]), 1_000_000 + i as u32 * 150, sha256d(&(i as u32).to_le_bytes()));
            longer.push(h);
        }
        let mut src2 = Fake { hs: longer.clone(), calls: 0 };
        assert_eq!(sync(&store, &p, &mut src2, &mut |_| {}).unwrap().added, 10);
        assert_eq!(store.len(), 70);
    }

    #[test]
    fn faelschungen_werden_abgelehnt() {
        let (p, hs) = chain(30, 150);
        // 1) Header mit zu leichtem Nachweis (Nonce kaputt): Fehler, nichts gespeichert wird danach angehängt
        let mut bad = hs.clone();
        let mut fixed = false;
        for nonce in 0u32..2000 {
            bad[20][108..112].copy_from_slice(&nonce.to_le_bytes());
            if spv::pow_hash(&bad[20]) > spv::from_compact(spv::bits(&bad[20])).0 {
                fixed = true;
                break;
            }
        }
        assert!(fixed);
        let store = tmp("b");
        let e = sync(&store, &p, &mut Fake { hs: bad, calls: 0 }, &mut |_| {}).unwrap_err();
        assert!(e.contains("Block 20"), "{e}");
        assert_eq!(store.len(), 0); // Batch wird nur ganz übernommen
        // 2) falsche Schwierigkeit (Bits verändert)
        let mut bad2 = hs.clone();
        bad2[10][104..108].copy_from_slice(&0x200ffffeu32.to_le_bytes());
        let store2 = tmp("c");
        let e2 = sync(&store2, &p, &mut Fake { hs: bad2, calls: 0 }, &mut |_| {}).unwrap_err();
        assert!(e2.contains("Block 10") && e2.contains("Schwierigkeit"), "{e2}");
        // 3) falscher Startblock
        let mut p3 = Params { pow_limit: p.pow_limit, genesis_hash: [9; 32], timespan: 150, checkpoints: vec![] };
        p3.genesis_hash[0] = 1;
        let e3 = sync(&tmp("d"), &p3, &mut Fake { hs: hs.clone(), calls: 0 }, &mut |_| {}).unwrap_err();
        assert!(e3.contains("Startblock"), "{e3}");
    }

    #[test]
    fn checkpoints_und_volle_pruefung_danach() {
        // 2 Checkpoint-Blöcke (2000 Header), danach 30 voll geprüfte
        let (mut p, hs) = chain(2030, 150);
        p.checkpoints = vec![sha256d(&hs[..1000].concat()), sha256d(&hs[1000..2000].concat())];
        assert_eq!(p.checkpointed_until(), 2000);
        let store = tmp("e");
        let mut src = Fake { hs: hs.clone(), calls: 0 };
        let r = sync(&store, &p, &mut src, &mut |_| {}).unwrap();
        assert_eq!((r.added, r.height), (2030, Some(2029)));
        // manipulierter Header im Checkpoint-Bereich -> Abweichung
        let mut bad = hs.clone();
        bad[1500][50] ^= 1;
        let e = sync(&tmp("f"), &p, &mut Fake { hs: bad, calls: 0 }, &mut |_| {}).unwrap_err();
        assert!(e.contains("Checkpoint-Abweichung bei Höhe 1000"), "{e}");
        // angefangener Block wird neu geholt: Datei mit 1500 Headern beginnt wieder bei 1000
        let store2 = tmp("g");
        store2.append(&hs[..1500].concat()).unwrap();
        let r2 = sync(&store2, &p, &mut Fake { hs: hs.clone(), calls: 0 }, &mut |_| {}).unwrap();
        assert_eq!(r2.height, Some(2029));
        assert_eq!(store2.len(), 2030);
    }

    #[test]
    fn umorganisation_wird_nachgezogen() {
        let (p, hs) = chain(120, 150);
        // Gegenkette: gleiche Köpfe bis 90, danach andere Blöcke (andere Merkle-Wurzel)
        let mut fork: Vec<Vec<u8>> = hs[..90].to_vec();
        for i in 90..125 {
            let h = mine(&p, Some(&fork[i - 1]), Some(&fork[i - 2]), 1_000_000 + i as u32 * 150 + 1, sha256d(&[9, i as u8]));
            fork.push(h);
        }
        let store = tmp("h");
        sync(&store, &p, &mut Fake { hs: hs.clone(), calls: 0 }, &mut |_| {}).unwrap();
        // wegen Checkpoint-Länge 0: Rücksprung bis Höhe 70 erlaubt (120-50), Gabelung bei 90 liegt dahinter
        let r = sync(&store, &p, &mut Fake { hs: fork.clone(), calls: 0 }, &mut |_| {}).unwrap();
        assert_eq!(r.height, Some(124));
        assert!(r.reorg >= 50);
        assert_eq!(&store.get(100).unwrap()[..], &fork[100][..]);
    }

    #[test]
    fn hashrate_aus_headern() {
        // 100 Header im Abstand von 150 s mit leichtem Ziel 0x2000ffff: Arbeit je Block = 2^256/(Ziel+1)
        let mut hs: Vec<[u8; HEADER_SIZE]> = Vec::new();
        for i in 0..100u32 {
            let mut h = [0u8; HEADER_SIZE];
            h[100..104].copy_from_slice(&(1_700_000_000u32 + i * 150).to_le_bytes());
            h[104..108].copy_from_slice(&0x1f00ffffu32.to_le_bytes());
            hs.push(h);
        }
        let r = hashrate_of(&hs).unwrap();
        let (t, _, _) = crate::spv::from_compact(0x1f00ffff);
        let tf = t.iter().fold(0.0f64, |a, b| a * 256.0 + *b as f64);
        let erwartet = 2f64.powi(256) / (tf + 1.0) / 150.0;
        assert!((r / erwartet - 1.0).abs() < 1e-9, "{r} vs {erwartet}");
        assert!(hashrate_of(&hs[..5]).is_none());
    }

    #[test]
    fn merkle_beweis_gegen_eigenen_header() {
        let (p, mut hs) = chain(5, 150);
        // Block 3 bekommt eine echte Wurzel aus zwei Transaktionen
        let t0 = crate::tx::Tx { version: 1, inputs: vec![crate::tx::TxIn { prev_txid: [0; 32], vout: 0xffff_ffff, script_sig: vec![1], sequence: 0 }], outputs: vec![], locktime: 0 };
        let t1 = crate::tx::Tx { version: 1, inputs: vec![crate::tx::TxIn { prev_txid: [1; 32], vout: 0, script_sig: vec![2], sequence: 0 }], outputs: vec![], locktime: 0 };
        let (id0, id1) = (crate::tx::txid_bytes(&t0.txid()).unwrap(), crate::tx::txid_bytes(&t1.txid()).unwrap());
        let mut cat = id0.to_vec();
        cat.extend_from_slice(&id1);
        let root = sha256d(&cat);
        hs[3] = mine(&p, Some(&hs[2]), Some(&hs[1]), 1_000_000 + 3 * 150, root);
        hs[4] = mine(&p, Some(&hs[3]), Some(&hs[2]), 1_000_000 + 4 * 150, [5; 32]);
        let store = tmp("i");
        sync(&store, &p, &mut Fake { hs, calls: 0 }, &mut |_| {}).unwrap();
        // Zweig in Anzeige-Reihenfolge (umgedreht), wie der Hub ihn liefert
        let disp = |b: &[u8; 32]| spv::hex_internal(b);
        let ok = check_proof(&store, &t1.txid(), t1.serialize().len(), 3, 1, &[disp(&id0)]).unwrap();
        assert_eq!(ok, Proof::Verified(2));
        assert_eq!(check_proof(&store, &t0.txid(), t0.serialize().len(), 3, 0, &[disp(&id1)]).unwrap(), Proof::Verified(2));
        // falsche Position / falsche Transaktion / falscher Block
        assert!(check_proof(&store, &t1.txid(), 10, 3, 0, &[disp(&id0)]).is_err());
        assert!(check_proof(&store, &t0.txid(), 10, 3, 1, &[disp(&id1)]).is_err());
        assert!(check_proof(&store, &t1.txid(), 10, 4, 1, &[disp(&id0)]).is_err());
        assert_eq!(check_proof(&store, &t1.txid(), 10, 99, 1, &[disp(&id0)]).unwrap(), Proof::NoHeader);
        assert!(check_proof(&store, &t1.txid(), 64, 3, 1, &[disp(&id0)]).is_err());
    }
}
