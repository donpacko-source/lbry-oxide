//! Streams veröffentlichen: Claim-Wert (Protobuf) bauen, mit dem Kanal signieren, Medientyp bestimmen.
//! Aufbau wie beim lbry-sdk: Wert = 0x01 || Kanal-Hash (20) || Signatur (64) || Protobuf.
//! Signiert wird sha256(erste Eingabe-txid (intern) || Kanal-Hash || Protobuf).

use crate::channel::bad_char;
use crate::claim::sha256;

pub const TITLE_MAX: usize = 200;
pub const DESC_MAX: usize = 1500;
pub const TAGS_MAX: usize = 5;

/// (Medientyp, Art) nach Dateiendung, Tabelle aus dem lbry-sdk.
pub fn media_type(file_name: &str) -> (String, String) {
    let ext = match file_name.rfind('.') {
        Some(i) => file_name[i..].trim().to_lowercase(),
        None => String::new(),
    };
    if ext.len() > 1 {
        for l in include_str!("mime_types.txt").lines() {
            let f: Vec<&str> = l.split('\t').collect();
            if f.len() == 3 && f[0] == ext {
                return (f[1].to_string(), f[2].to_string());
            }
        }
        return (format!("application/x-ext-{}", &ext[1..]), "binary".to_string());
    }
    ("application/octet-stream".to_string(), "binary".to_string())
}

/// Claim-Name eines Streams (die URL `lbry://@kanal/name`).
pub fn stream_name(input: &str) -> Result<String, String> {
    let t = input.trim();
    if t.is_empty() {
        return Err("Name fehlt".into());
    }
    if let Some(c) = t.chars().find(|c| bad_char(*c)) {
        return Err(format!("Zeichen {:?} ist in Namen nicht erlaubt", c));
    }
    if t.len() > 255 {
        return Err("Name zu lang".into());
    }
    Ok(t.to_string())
}

/// Vorschlag für den Namen aus dem Titel: klein, Leerzeichen und Sonderzeichen zu "-".
pub fn slug(title: &str) -> String {
    let mut out = String::new();
    for c in title.trim().chars() {
        let c = c.to_lowercase().next().unwrap_or(c);
        if c.is_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let out = out.trim_end_matches('-').to_string();
    out.chars().take(80).collect()
}

fn varint(mut n: u64, out: &mut Vec<u8>) {
    loop {
        let b = (n & 0x7f) as u8;
        n >>= 7;
        if n == 0 {
            out.push(b);
            return;
        }
        out.push(b | 0x80);
    }
}

fn put_bytes(field: u32, data: &[u8], out: &mut Vec<u8>) {
    varint(((field as u64) << 3) | 2, out);
    varint(data.len() as u64, out);
    out.extend_from_slice(data);
}

fn put_varint(field: u32, n: u64, out: &mut Vec<u8>) {
    varint((field as u64) << 3, out);
    varint(n, out);
}

pub struct Meta<'a> {
    pub title: &'a str,
    pub description: &'a str,
    pub thumbnail_url: &'a str,
    pub tags: Vec<String>,
}

/// Tags aus Komma-Liste: klein, ohne Leerraum am Rand, höchstens 5, je höchstens 50 Zeichen.
pub fn parse_tags(s: &str) -> Vec<String> {
    keep_tags(s, &[])
}

/// Tags beim Ändern eines Eintrags. Andere LBRY-Apps schreiben mehr als fünf und steuern mit manchen etwas, zum Beispiel, wer ein
/// Video sehen darf: Was schon drin steht, bleibt genau so stehen, solange man es nicht selbst löscht.
pub fn keep_tags(s: &str, old: &[String]) -> Vec<String> {
    if !old.is_empty() && s == old.join(", ") {
        return old.to_vec();
    }
    let mut v: Vec<String> = Vec::new();
    for t in s.split(',').map(str::trim) {
        let had = old.iter().any(|o| o == t);
        let t = if had { t.to_string() } else { t.to_lowercase() };
        if t.is_empty() || !had && (t.chars().count() > 50 || t.chars().any(|c| c.is_control())) || v.contains(&t) {
            continue;
        }
        v.push(t);
        if v.len() == TAGS_MAX.max(old.len()) {
            break;
        }
    }
    v
}

/// Weitere Angaben eines Stream-Claims (alles optional): Sprache, Lizenz, Autor, Video-Maße.
#[derive(Default, Clone, Debug)]
pub struct Extra {
    /// ISO-639-1-Sprachcodes, z. B. "de" (höchstens 3).
    pub languages: Vec<String>,
    pub license: String,
    pub license_url: String,
    pub author: String,
    pub width: u32,
    pub height: u32,
    /// Länge in Sekunden.
    pub duration: u32,
    /// Preis, None = kostenlos.
    pub fee: Option<crate::claim::Fee>,
}

/// Sprachcodes in der Reihenfolge des Protobuf-Enums `Language.Language` (lbry-sdk claim.proto). Index = Zahl im Claim.
const LANGS: [&str; 185] = [
    "", "en", "aa", "ab", "ae", "af", "ak", "am", "an", "ar", "as", "av",
    "ay", "az", "ba", "be", "bg", "bh", "bi", "bm", "bn", "bo", "br", "bs",
    "ca", "ce", "ch", "co", "cr", "cs", "cu", "cv", "cy", "da", "de", "dv",
    "dz", "ee", "el", "eo", "es", "et", "eu", "fa", "ff", "fi", "fj", "fo",
    "fr", "fy", "ga", "gd", "gl", "gn", "gu", "gv", "ha", "he", "hi", "ho",
    "hr", "ht", "hu", "hy", "hz", "ia", "id", "ie", "ig", "ii", "ik", "io",
    "is", "it", "iu", "ja", "jv", "ka", "kg", "ki", "kj", "kk", "kl", "km",
    "kn", "ko", "kr", "ks", "ku", "kv", "kw", "ky", "la", "lb", "lg", "li",
    "ln", "lo", "lt", "lu", "lv", "mg", "mh", "mi", "mk", "ml", "mn", "mr",
    "ms", "mt", "my", "na", "nb", "nd", "ne", "ng", "nl", "nn", "no", "nr",
    "nv", "ny", "oc", "oj", "om", "or", "os", "pa", "pi", "pl", "ps", "pt",
    "qu", "rm", "rn", "ro", "ru", "rw", "sa", "sc", "sd", "se", "sg", "si",
    "sk", "sl", "sm", "sn", "so", "sq", "sr", "ss", "st", "su", "sv", "sw",
    "ta", "te", "tg", "th", "ti", "tk", "tl", "tn", "to", "tr", "ts", "tt",
    "tw", "ty", "ug", "uk", "ur", "uz", "ve", "vi", "vo", "wa", "wo", "xh",
    "yi", "yo", "za", "zh", "zu",
];

/// Zahl im Claim für einen Sprachcode wie "de" (None bei unbekanntem Code).
pub fn lang_num(code: &str) -> Option<u64> {
    let c = code.trim().to_ascii_lowercase();
    if c.is_empty() {
        return None;
    }
    LANGS.iter().position(|l| *l == c).map(|i| i as u64)
}

/// Sprachcode zu einer Zahl aus dem Claim
pub fn lang_code(n: u64) -> Option<&'static str> {
    LANGS.get(n as usize).copied().filter(|l| !l.is_empty())
}

/// Lizenz-Schlüssel der Oberfläche → (Name, Adresse). Der Name steht so im Claim.
pub fn license_info(key: &str) -> Option<(&'static str, &'static str)> {
    Some(match key {
        "pd" => ("Public Domain", ""),
        "cc0" => ("CC0 1.0 Universal", "https://creativecommons.org/publicdomain/zero/1.0/"),
        "by" => ("Creative Commons Attribution 4.0 International", "https://creativecommons.org/licenses/by/4.0/"),
        "by-sa" => ("Creative Commons Attribution-ShareAlike 4.0 International", "https://creativecommons.org/licenses/by-sa/4.0/"),
        "by-nc" => ("Creative Commons Attribution-NonCommercial 4.0 International", "https://creativecommons.org/licenses/by-nc/4.0/"),
        "by-nd" => ("Creative Commons Attribution-NoDerivatives 4.0 International", "https://creativecommons.org/licenses/by-nd/4.0/"),
        "by-nc-sa" => ("Creative Commons Attribution-NonCommercial-ShareAlike 4.0 International", "https://creativecommons.org/licenses/by-nc-sa/4.0/"),
        "by-nc-nd" => ("Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International", "https://creativecommons.org/licenses/by-nc-nd/4.0/"),
        "arr" => ("All rights reserved", ""),
        _ => return None,
    })
}

/// Alle Schlüssel, die `license_info` kennt
pub const LICENSES: [&str; 9] = ["pd", "cc0", "by", "by-sa", "by-nc", "by-nd", "by-nc-sa", "by-nc-nd", "arr"];

/// Schlüssel zu einem Lizenznamen aus einem Eintrag, leer bei unbekannten
pub fn license_key(name: &str) -> &'static str {
    LICENSES.into_iter().find(|k| license_info(k).is_some_and(|l| l.0 == name)).unwrap_or("")
}

const AUTHOR_MAX: usize = 100;

fn check_extra(x: &Extra) -> Result<(), String> {
    if x.languages.len() > 3 {
        return Err("Höchstens 3 Sprachen".into());
    }
    for l in &x.languages {
        if lang_num(l).is_none() {
            return Err(format!("Sprachcode unbekannt: {l}"));
        }
    }
    if x.author.chars().count() > AUTHOR_MAX || x.author.chars().any(|c| c.is_control()) {
        return Err(format!("Autor ungültig (höchstens {AUTHOR_MAX} Zeichen, keine Steuerzeichen)"));
    }
    if x.license.chars().count() > 150 || x.license.chars().any(|c| c.is_control()) {
        return Err("Lizenz ungültig".into());
    }
    let u = x.license_url.trim();
    if !u.is_empty() && (!u.starts_with("https://") || u.len() > 300 || u.chars().any(|c| c.is_whitespace() || c.is_control() || c == '"' || c == '<' || c == '>')) {
        return Err("Lizenz-Adresse ungültig".into());
    }
    if x.width > 100_000 || x.height > 100_000 || x.duration > 10_000_000 {
        return Err("Video-Maße unplausibel".into());
    }
    Ok(())
}

pub struct Source<'a> {
    pub file_hash: &'a [u8],
    pub sd_hash: &'a [u8],
    pub file_name: &'a str,
    pub size: u64,
    pub media_type: &'a str,
}

/// Prüft Titel und Beschreibung. `was` ist der bisherige Eintrag: Andere LBRY-Apps erlauben längere Texte, so lang wie bisher dürfen sie bleiben.
fn check_text(title: &str, description: &str, was: &crate::claim::ClaimInfo) -> Result<(), String> {
    for (what, new, old, max) in [("Titel", title, &was.title, TITLE_MAX), ("Beschreibung", description, &was.description, DESC_MAX)] {
        let max = max.max(old.chars().count());
        if new.chars().count() > max {
            return Err(format!("{what} zu lang (höchstens {max} Zeichen)"));
        }
        if new.chars().any(|c| c.is_control() && c != '\n' && !old.contains(c)) {
            return Err("Titel/Beschreibung enthalten Steuerzeichen".into());
        }
    }
    Ok(())
}

/// Der Eintrag, wie er bisher dasteht (Protobuf ohne Versionsbyte)
fn info_of(m: &[u8]) -> Result<crate::claim::ClaimInfo, String> {
    crate::claim::decode_value(&[&[0u8][..], m].concat())
}

/// Prüft Titel, Beschreibung und Vorschaubild-Adresse. `was`: der bisherige Eintrag, bei einem neuen leer
fn check_meta(meta: &Meta, was: &crate::claim::ClaimInfo) -> Result<(), String> {
    if meta.title.trim().is_empty() {
        return Err("Titel fehlt".into());
    }
    check_text(meta.title, meta.description, was)?;
    let u = meta.thumbnail_url.trim();
    if !u.is_empty() && u != was.thumbnail_url.trim() && (!(u.starts_with("https://") || u.starts_with("http://")) || u.len() > 400 || u.chars().any(|c| c.is_whitespace() || c.is_control() || c == '"' || c == '<' || c == '>')) {
        return Err("Vorschaubild-Adresse ungültig (nur http/https, ohne Leerzeichen)".into());
    }
    Ok(())
}

/// Höchstzahl Einträge einer Playlist (hält den Claim weit unter der Größengrenze der Chain).
pub const COLLECTION_MAX: usize = 200;

/// Verweise einer Playlist (Feld 2 der ClaimList), in der Reihenfolge der Anzeige
fn references(ids: &[String], max: usize) -> Result<Vec<u8>, String> {
    if ids.is_empty() {
        return Err("Die Playlist ist leer".into());
    }
    if ids.len() > max {
        return Err(format!("Zu viele Einträge (höchstens {max})"));
    }
    let mut seen = std::collections::HashSet::new();
    let mut list = Vec::new();
    for id in ids {
        let id = id.trim().to_lowercase();
        if id.len() != 40 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("Claim-ID ungültig".into());
        }
        if !seen.insert(id.clone()) {
            return Err("Ein Eintrag kommt doppelt vor".into());
        }
        let mut h = crate::claim::from_hex(&id)?;
        h.reverse();
        let mut r = Vec::new();
        put_bytes(1, &h, &mut r);
        put_bytes(2, &r, &mut list);
    }
    Ok(list)
}

/// Protobuf einer Sammlung (Playlist), Schema lbryio/types v2: Claim.collection = 3, ClaimList { list_type = 1 (0 = COLLECTION,
/// wird als Standardwert nicht geschrieben), claim_references = 2 (je ClaimReference { claim_hash = 1, 20 Byte in Chain-Reihenfolge }) }.
/// `ids` sind Claim-IDs in Anzeige-Reihenfolge (Hex); die Reihenfolge der Playlist bleibt erhalten.
pub fn collection_message(ids: &[String], meta: &Meta) -> Result<Vec<u8>, String> {
    check_meta(meta, &Default::default())?;
    let mut m = Vec::new();
    put_bytes(3, &references(ids, COLLECTION_MAX)?, &mut m);
    append_meta(meta, &mut m);
    Ok(m)
}

/// Hängt Titel (8), Beschreibung (9), Vorschaubild (10) und Tags (11) an.
fn append_meta(meta: &Meta, m: &mut Vec<u8>) {
    let u = meta.thumbnail_url.trim();
    put_bytes(8, meta.title.trim().as_bytes(), m);
    if !meta.description.is_empty() {
        put_bytes(9, meta.description.as_bytes(), m);
    }
    if !u.is_empty() {
        let mut th = Vec::new();
        put_bytes(5, u.as_bytes(), &mut th);
        put_bytes(10, &th, m);
    }
    for t in &meta.tags {
        put_bytes(11, t.as_bytes(), m);
    }
}

fn read_varint(m: &[u8], j: &mut usize) -> Result<u64, String> {
    let mut v = 0u64;
    for k in 0..10 {
        let b = *m.get(*j).ok_or("Claim-Wert: unerwartetes Ende")?;
        *j += 1;
        v |= ((b & 0x7f) as u64) << (7 * k);
        if b & 0x80 == 0 {
            return Ok(v);
        }
    }
    Err("Claim-Wert: Zahl zu lang".into())
}

/// Felder eines Claims und seines Stream-Teils (Schema lbryio/types v2)
const CLAIM_FIELDS: [u32; 10] = [1, 2, 3, 4, 8, 9, 10, 11, 12, 13];
const STREAM_FIELDS: [u32; 10] = [1, 2, 3, 4, 5, 6, 10, 11, 12, 13];

/// Setzt Felder in aufsteigender Reihenfolge zusammen, Unbekanntes ans Ende: So schreibt sie auch das lbry-sdk. Das ist Pflicht, denn
/// Suchserver und andere LBRY-Apps lesen einen Eintrag ein, schreiben ihn neu und prüfen damit die Unterschrift des Kanals. Stünden die
/// Felder anders, gälte der Eintrag dort als nicht unterschrieben.
fn ordered(mut parts: Vec<(u32, Vec<u8>)>, known: &[u32]) -> Vec<u8> {
    parts.sort_by_key(|(f, _)| if known.contains(f) { *f } else { u32::MAX });
    parts.into_iter().flat_map(|x| x.1).collect()
}

fn parts_of(m: &[u8]) -> Result<Vec<(u32, Vec<u8>)>, String> {
    Ok(raw_fields(m)?.into_iter().map(|(f, a, b)| (f, m[a..b].to_vec())).collect())
}

/// Inhalt eines Feldes mit Längenangabe
fn inner(field: &[u8]) -> Result<&[u8], String> {
    let mut j = 0usize;
    read_varint(field, &mut j)?;
    let n = read_varint(field, &mut j)? as usize;
    field.get(j..j + n).ok_or_else(|| "Claim-Wert: unerwartetes Ende".to_string())
}

/// Stehen die Felder so, dass andere Apps die Unterschrift anerkennen? Bis 0.8.1 stimmte das nach einer Änderung nicht immer.
pub fn is_ordered(m: &[u8]) -> bool {
    let up = |m: &[u8]| raw_fields(m).is_ok_and(|f| f.windows(2).all(|w| w[0].0 <= w[1].0));
    up(m) && parts_of(m).is_ok_and(|p| p.iter().filter(|x| x.0 == 1).all(|x| inner(&x.1).is_ok_and(up)))
}

/// Ändert den Stream-Teil eines Eintrags. Alles andere bleibt, wie es ist.
fn map_stream(old: &[u8], f: impl FnOnce(&mut Vec<(u32, Vec<u8>)>)) -> Result<Vec<u8>, String> {
    let mut top = parts_of(old)?;
    let at: Vec<usize> = top.iter().enumerate().filter(|x| x.1 .0 == 1).map(|x| x.0).collect();
    let [i] = at[..] else { return Err("Das ist kein Stream-Claim".into()) };
    let mut parts = parts_of(inner(&top[i].1)?)?;
    f(&mut parts);
    let mut n = Vec::new();
    put_bytes(1, &ordered(parts, &STREAM_FIELDS), &mut n);
    top[i].1 = n;
    Ok(ordered(top, &CLAIM_FIELDS))
}

/// Ändert Titel, Beschreibung, Vorschaubild und Tags eines bestehenden Eintrags (Protobuf ohne Signatur).
/// Alles andere (Datei, Hashes, Zeitpunkt, Sprache, unbekannte Felder) wird unverändert übernommen.
fn with_meta(old: &[u8], meta: &Meta) -> Result<Vec<(u32, Vec<u8>)>, String> {
    check_meta(meta, &info_of(old)?)?;
    let mut top = parts_of(old)?;
    top.retain(|x| !matches!(x.0, 8..=11));
    let mut m = Vec::new();
    append_meta(meta, &mut m);
    top.extend(parts_of(&m)?);
    Ok(top)
}

pub fn edit_message(old: &[u8], meta: &Meta) -> Result<Vec<u8>, String> {
    let top = with_meta(old, meta)?;
    if !top.iter().any(|x| x.0 == 1) {
        return Err("Das ist kein Stream-Claim".into());
    }
    map_stream(&ordered(top, &CLAIM_FIELDS), |_| ())
}

/// Ändert eine Playlist: Titel, Beschreibung, Vorschaubild, Tags und auf Wunsch die Einträge. Die Art der Liste und alles Übrige bleiben.
pub fn collection_edit_message(old: &[u8], ids: Option<&[String]>, meta: &Meta) -> Result<Vec<u8>, String> {
    let mut top = with_meta(old, meta)?;
    let at = top.iter().position(|x| x.0 == 3).ok_or("Das ist keine Playlist")?;
    if let Some(ids) = ids {
        let mut list = parts_of(inner(&top[at].1)?)?;
        let had = list.iter().filter(|x| x.0 == 2).count();
        list.retain(|x| x.0 != 2);
        // Anderswo angelegte Playlists dürfen länger sein
        list.extend(parts_of(&references(ids, COLLECTION_MAX.max(had))?)?);
        let mut n = Vec::new();
        put_bytes(3, &ordered(list, &[1, 2]), &mut n);
        top[at].1 = n;
    }
    Ok(ordered(top, &CLAIM_FIELDS))
}

/// Setzt Name und Adresse der Lizenz neu, leer = keine Angabe.
pub fn with_license(old: &[u8], name: &str, url: &str) -> Result<Vec<u8>, String> {
    check_extra(&Extra { license: name.into(), license_url: url.into(), ..Default::default() })?;
    map_stream(old, |p| {
        p.retain(|x| !matches!(x.0, 3 | 4));
        for (f, v) in [(3, name.trim()), (4, url.trim())] {
            if !v.is_empty() {
                let mut b = Vec::new();
                put_bytes(f, v.as_bytes(), &mut b);
                p.push((f, b));
            }
        }
    })
}

/// Tauscht die Datei eines Eintrags aus. Maße und Länge gehören zur Datei und werden mit ersetzt, der Zeitpunkt der Veröffentlichung bleibt.
pub fn with_file(old: &[u8], src: &Source, width: u32, height: u32, duration: u32) -> Result<Vec<u8>, String> {
    // Den Stream-Teil so bauen wie bei einer neuen Veröffentlichung und daraus nur nehmen, was die Datei beschreibt
    let m = stream_message_ex(src, &Meta { title: "x", description: "", thumbnail_url: "", tags: vec![] }, 1, &Extra { width, height, duration, ..Default::default() })?;
    let stream = parts_of(&m)?.into_iter().find(|x| x.0 == 1).ok_or("Das ist kein Stream-Claim")?;
    let fresh = parts_of(inner(&stream.1)?)?;
    map_stream(old, |p| {
        p.retain(|x| !matches!(x.0, 1 | 10..=13));
        p.extend(fresh.into_iter().filter(|x| matches!(x.0, 1 | 10..=13)));
    })
}

/// Angaben eines Kanals, die sich ändern lassen (alles optional außer dass die Längen stimmen).
pub struct ChanMeta<'a> {
    pub title: &'a str,
    pub description: &'a str,
    pub thumbnail_url: &'a str,
    pub cover_url: &'a str,
    pub website_url: &'a str,
    pub email: &'a str,
    pub tags: Vec<String>,
}

fn url_ok(u: &str) -> bool {
    u.is_empty() || ((u.starts_with("https://") || u.starts_with("http://")) && u.len() <= 400 && !u.chars().any(|c| c.is_whitespace() || c.is_control() || c == '"' || c == '<' || c == '>'))
}

/// Prüft, was sich gegenüber dem bisherigen Kanal ändert. Was andere LBRY-Apps hineingeschrieben haben, darf stehen bleiben.
fn check_chan(m: &ChanMeta, was: &crate::claim::ClaimInfo) -> Result<(), String> {
    check_text(m.title, m.description, was)?;
    for (what, new, old) in [("Profilbild", m.thumbnail_url, &was.thumbnail_url), ("Banner", m.cover_url, &was.cover_url), ("Website", m.website_url, &was.website_url)] {
        if new.trim() != old.trim() && !url_ok(new.trim()) {
            return Err(format!("{what}-Adresse ungültig (nur http/https, ohne Leerzeichen)"));
        }
    }
    let e = m.email.trim();
    if !e.is_empty() && e != was.email.trim() && (e.len() > 100 || !e.contains('@') || e.chars().any(|c| c.is_whitespace() || c.is_control())) {
        return Err("E-Mail-Adresse ungültig".into());
    }
    Ok(())
}

/// Zerlegt eine Protobuf-Nachricht in (Feldnummer, Anfang, Ende) der Rohbytes.
fn raw_fields(old: &[u8]) -> Result<Vec<(u32, usize, usize)>, String> {
    let mut v = Vec::new();
    let mut j = 0usize;
    while j < old.len() {
        let start = j;
        let tag = read_varint(old, &mut j)?;
        match tag & 7 {
            0 => {
                read_varint(old, &mut j)?;
            }
            1 => j = j.checked_add(8).filter(|e| *e <= old.len()).ok_or("Claim-Wert: unerwartetes Ende")?,
            2 => {
                let n = read_varint(old, &mut j)? as usize;
                j = j.checked_add(n).filter(|e| *e <= old.len()).ok_or("Claim-Wert: unerwartetes Ende")?;
            }
            5 => j = j.checked_add(4).filter(|e| *e <= old.len()).ok_or("Claim-Wert: unerwartetes Ende")?,
            _ => return Err("Claim-Wert: unbekannter Feldtyp".into()),
        }
        v.push(((tag >> 3) as u32, start, j));
    }
    Ok(v)
}

/// Ändert Titel, Beschreibung, Profilbild, Tags (oben) sowie Banner, Website und E-Mail (im Kanal-Teil) eines bestehenden
/// Kanal-Claims. Öffentlicher Schlüssel, ausgewählte Claims (featured) und unbekannte Felder bleiben unverändert.
/// `old` ist die Protobuf-Nachricht ohne das Versionsbyte.
pub fn channel_edit_message(old: &[u8], m: &ChanMeta) -> Result<Vec<u8>, String> {
    check_chan(m, &info_of(old)?)?;
    let top = raw_fields(old)?;
    let mut out = Vec::with_capacity(old.len() + 128);
    let mut found = false;
    for (f, s, e) in &top {
        if *f == 2 {
            if found {
                return Err("Kanal-Claim hat zwei Kanal-Teile".into());
            }
            found = true;
            // Inhalt des Kanal-Teils: Länge und Rohbytes lesen
            let mut j = *s;
            read_varint(old, &mut j)?;
            let n = read_varint(old, &mut j)? as usize;
            let inner = &old[j..j + n];
            debug_assert_eq!(j + n, *e);
            let mut ch = Vec::with_capacity(n + 128);
            let mut put = false;
            let mut add_new = |ch: &mut Vec<u8>| {
                if !m.email.trim().is_empty() {
                    put_bytes(2, m.email.trim().as_bytes(), ch);
                }
                if !m.website_url.trim().is_empty() {
                    put_bytes(3, m.website_url.trim().as_bytes(), ch);
                }
                if !m.cover_url.trim().is_empty() {
                    let mut src = Vec::new();
                    put_bytes(5, m.cover_url.trim().as_bytes(), &mut src);
                    put_bytes(4, &src, ch);
                }
            };
            for (cf, cs, ce) in raw_fields(inner)? {
                if cf > 4 && !put {
                    add_new(&mut ch);
                    put = true;
                }
                if matches!(cf, 2..=4) {
                    continue;
                }
                ch.extend_from_slice(&inner[cs..ce]);
            }
            if !put {
                add_new(&mut ch);
            }
            put_bytes(2, &ch, &mut out);
        } else if matches!(*f, 8..=11) {
            continue;
        } else {
            out.extend_from_slice(&old[*s..*e]);
        }
    }
    if !found {
        return Err("Das ist kein Kanal-Claim".into());
    }
    let t = m.thumbnail_url.trim();
    if !m.title.trim().is_empty() {
        put_bytes(8, m.title.trim().as_bytes(), &mut out);
    }
    if !m.description.is_empty() {
        put_bytes(9, m.description.as_bytes(), &mut out);
    }
    if !t.is_empty() {
        let mut th = Vec::new();
        put_bytes(5, t.as_bytes(), &mut th);
        put_bytes(10, &th, &mut out);
    }
    for tg in &m.tags {
        put_bytes(11, tg.as_bytes(), &mut out);
    }
    Ok(ordered(parts_of(&out)?, &CLAIM_FIELDS))
}

/// Protobuf des Stream-Claims (ohne Versionsbyte und Signatur).
pub fn stream_message(src: &Source, meta: &Meta, release_time: u64) -> Result<Vec<u8>, String> {
    stream_message_ex(src, meta, release_time, &Extra::default())
}

/// Wie `stream_message`, mit Sprache, Lizenz, Autor und Video-Maßen. Felder in Protobuf-Reihenfolge, wie lbry-sdk sie schreibt.
fn fee_message(f: &crate::claim::Fee) -> Vec<u8> {
    let mut m = Vec::new();
    put_varint(1, f.currency, &mut m);
    if !f.address.is_empty() {
        put_bytes(2, &f.address, &mut m);
    }
    put_varint(3, f.amount, &mut m);
    m
}

/// Preis aus dem Formular: Währung "" (kostenlos) oder "lbc".
pub fn parse_fee(cur: &str, amount: &str) -> Result<Option<crate::claim::Fee>, String> {
    let (currency, amount) = match cur.trim().to_ascii_lowercase().as_str() {
        "" => return Ok(None),
        "lbc" => (1, crate::tx::parse_lbc(amount)?),
        _ => return Err("Währung unbekannt".into()),
    };
    if !(100_000..=1_000_000 * crate::tx::DEWIES).contains(&amount) {
        return Err("Preis: mindestens 0,001 LBC, höchstens 1 Million LBC".into());
    }
    Ok(Some(crate::claim::Fee { currency, amount, address: Vec::new() }))
}

/// Setzt oder entfernt den Preis in einer bestehenden Claim-Nachricht. Alles andere bleibt, wie es ist.
pub fn with_fee(old: &[u8], fee: Option<&crate::claim::Fee>) -> Result<Vec<u8>, String> {
    map_stream(old, |p| {
        p.retain(|x| x.0 != 6);
        if let Some(f) = fee {
            let mut b = Vec::new();
            put_bytes(6, &fee_message(f), &mut b);
            p.push((6, b));
        }
    })
}

/// Repost wie im lbry-sdk: Claim { repost = 4: ClaimReference { claim_hash = 1 } }.
pub fn repost_message(claim_id: &str) -> Result<Vec<u8>, String> {
    let mut h = crate::claim::from_hex(claim_id)?;
    if h.len() != 20 {
        return Err("Claim-ID ungültig".into());
    }
    h.reverse();
    let (mut r, mut m) = (Vec::new(), Vec::new());
    put_bytes(1, &h, &mut r);
    put_bytes(4, &r, &mut m);
    Ok(m)
}

pub fn stream_message_ex(src: &Source, meta: &Meta, release_time: u64, extra: &Extra) -> Result<Vec<u8>, String> {
    if src.file_hash.len() != 48 || src.sd_hash.len() != 48 {
        return Err("Hash hat nicht 48 Byte".into());
    }
    check_meta(meta, &Default::default())?;
    check_extra(extra)?;
    let mut source = Vec::new();
    put_bytes(1, src.file_hash, &mut source);
    put_bytes(2, src.file_name.as_bytes(), &mut source);
    put_varint(3, src.size, &mut source);
    put_bytes(4, src.media_type.as_bytes(), &mut source);
    put_bytes(6, src.sd_hash, &mut source);
    let mut stream = Vec::new();
    put_bytes(1, &source, &mut stream);
    if !extra.author.trim().is_empty() {
        put_bytes(2, extra.author.trim().as_bytes(), &mut stream);
    }
    if !extra.license.is_empty() {
        put_bytes(3, extra.license.as_bytes(), &mut stream);
    }
    if !extra.license_url.trim().is_empty() {
        put_bytes(4, extra.license_url.trim().as_bytes(), &mut stream);
    }
    put_varint(5, release_time, &mut stream);
    if let Some(f) = &extra.fee {
        put_bytes(6, &fee_message(f), &mut stream);
    }
    if src.media_type.starts_with("video/") && (extra.duration > 0 || extra.width > 0 || extra.height > 0) {
        let mut v = Vec::new();
        if extra.width > 0 {
            put_varint(1, extra.width as u64, &mut v);
        }
        if extra.height > 0 {
            put_varint(2, extra.height as u64, &mut v);
        }
        if extra.duration > 0 {
            put_varint(3, extra.duration as u64, &mut v);
        }
        put_bytes(11, &v, &mut stream);
    }
    let mut m = Vec::new();
    put_bytes(1, &stream, &mut m);
    append_meta(meta, &mut m);
    // Sprachen (Claim-Feld 12): Language { language = 1 (Zahl) }
    for l in &extra.languages {
        if let Some(n) = lang_num(l) {
            let mut lm = Vec::new();
            put_varint(1, n, &mut lm);
            put_bytes(12, &lm, &mut m);
        }
    }
    Ok(m)
}

pub fn signing_digest(first_input_txid_internal: &[u8; 32], channel_hash: &[u8; 20], message: &[u8]) -> [u8; 32] {
    let mut b = Vec::with_capacity(52 + message.len());
    b.extend_from_slice(first_input_txid_internal);
    b.extend_from_slice(channel_hash);
    b.extend_from_slice(message);
    sha256(&b)
}

/// Prüfsumme, die das Netz für Kanal-Signaturen verwendet (Form 5, am 21.12.2026 an 600 fremden Claims belegt):
/// SHA-256 über den vollen Outpoint der ersten Eingabe (Hash 32 Byte + Ausgangsnummer 4 Byte little endian) + Kanal-Hash + Nachricht.
pub fn signing_digest_outpoint(first_input_txid_internal: &[u8; 32], first_input_vout: u32, channel_hash: &[u8; 20], message: &[u8]) -> [u8; 32] {
    let mut b = Vec::with_capacity(56 + message.len());
    b.extend_from_slice(first_input_txid_internal);
    b.extend_from_slice(&first_input_vout.to_le_bytes());
    b.extend_from_slice(channel_hash);
    b.extend_from_slice(message);
    sha256(&b)
}

pub fn signed_value(channel_hash: &[u8; 20], signature: &[u8; 64], message: &[u8]) -> Vec<u8> {
    let mut v = vec![1u8];
    v.extend_from_slice(channel_hash);
    v.extend_from_slice(signature);
    v.extend_from_slice(message);
    v
}

/// Länge des Wertes im Voraus (für die Gebühr, bevor die Signatur feststeht).
pub fn signed_len(message: &[u8]) -> usize {
    85 + message.len()
}

#[cfg(test)]
mod tests {
    /// Referenz: Claim mit denselben Angaben, vom Original-Schema des lbry-sdk (claim.proto) serialisiert.
    const REF_EX: &str = "0af5010a780a300707070707070707070707070707070707070707070707070707070707070707070707070707070707070707070707071205612e6d7034180a2209766964656f2f6d70343230080808080808080808080808080808080808080808080808080808080808080808080808080808080808080808080808120a4d6178204d75737465721a2e437265617469766520436f6d6d6f6e73204174747269627574696f6e20342e3020496e7465726e6174696f6e616c222c68747470733a2f2f6372656174697665636f6d6d6f6e732e6f72672f6c6963656e7365732f62792f342e302f2880f09dc7065a0908800f10b80818f20542094d65696e2046696c6d4a045465787452182a1668747470733a2f2f782e746573742f742f612e6a70675a066d61747572655a04746573746202082262020801";

    fn ref_src<'a>(fh: &'a [u8], sh: &'a [u8]) -> Source<'a> {
        Source { file_hash: fh, sd_hash: sh, file_name: "a.mp4", size: 10, media_type: "video/mp4" }
    }

    #[test]
    fn sprachen_wie_im_original_schema() {
        assert_eq!(lang_num("en"), Some(1));
        assert_eq!(lang_num("de"), Some(34));
        assert_eq!(lang_num("DE"), Some(34));
        assert_eq!(lang_num("zh"), Some(183));
        assert_eq!(lang_num("zu"), Some(184));
        assert_eq!(lang_num("xx"), None);
        assert_eq!(lang_num(""), None);
        let mut seen = std::collections::HashSet::new();
        for l in LANGS.iter().skip(1) {
            assert_eq!(l.len(), 2, "{l}");
            assert!(seen.insert(*l), "doppelt: {l}");
        }
    }

    #[test]
    fn claim_mit_allen_angaben_gleicht_dem_original() {
        let (fh, sh) = ([7u8; 48], [8u8; 48]);
        let (lic, url) = license_info("by").unwrap();
        let extra = Extra {
            languages: vec!["de".into(), "en".into()],
            license: lic.into(),
            license_url: url.into(),
            author: "Max Muster".into(),
            width: 1920,
            height: 1080,
            duration: 754,
            fee: None,
        };
        let meta = Meta { title: "Mein Film", description: "Text", thumbnail_url: "https://x.test/t/a.jpg", tags: vec!["mature".into(), "test".into()] };
        let m = stream_message_ex(&ref_src(&fh, &sh), &meta, 1_760_000_000, &extra).unwrap();
        assert_eq!(crate::claim::to_hex(&m), REF_EX);
        // und unser eigener Leser findet alles wieder
        let mut v = vec![0u8];
        v.extend_from_slice(&m);
        let info = crate::claim::decode_value(&v).unwrap();
        assert_eq!((info.author.as_str(), info.license.as_str()), ("Max Muster", lic));
        assert_eq!((info.width, info.height, info.duration), (1920, 1080, 754));
        assert_eq!(info.release_time, 1_760_000_000);
        assert_eq!(info.thumbnail_url, "https://x.test/t/a.jpg");
        assert_eq!(info.tags, vec!["mature".to_string(), "test".to_string()]);
    }

    #[test]
    fn ohne_angaben_bleibt_alles_wie_vorher() {
        let (fh, sh) = ([7u8; 48], [8u8; 48]);
        let meta = Meta { title: "Alt", description: "", thumbnail_url: "", tags: vec![] };
        let a = stream_message(&ref_src(&fh, &sh), &meta, 77).unwrap();
        let b = stream_message_ex(&ref_src(&fh, &sh), &meta, 77, &Extra::default()).unwrap();
        assert_eq!(a, b);
        // Referenz vom Original-Schema (ohne Extras)
        assert_eq!(crate::claim::to_hex(&a), "0a7c0a780a300707070707070707070707070707070707070707070707070707070707070707070707070707070707070707070707071205612e6d7034180a2209766964656f2f6d70343230080808080808080808080808080808080808080808080808080808080808080808080808080808080808080808080808284d4203416c74");
    }

    #[test]
    fn video_maße_nur_bei_videos_und_pruefungen() {
        let (fh, sh) = ([7u8; 48], [8u8; 48]);
        let meta = Meta { title: "T", description: "", thumbnail_url: "", tags: vec![] };
        let x = Extra { duration: 10, width: 1, height: 2, ..Default::default() };
        let audio = Source { file_hash: &fh, sd_hash: &sh, file_name: "a.mp3", size: 1, media_type: "audio/mpeg" };
        let with = stream_message_ex(&ref_src(&fh, &sh), &meta, 1, &x).unwrap();
        let without = stream_message_ex(&audio, &meta, 1, &x).unwrap();
        assert!(with.len() > without.len() - 5, "Audio bekommt kein Video-Feld");
        assert!(!without.windows(2).any(|w| w == [0x5a, 0x06]), "kein Video-Feld bei Audio");
        for bad in [
            Extra { languages: vec!["xx".into()], ..Default::default() },
            Extra { languages: vec!["de".into(), "en".into(), "fr".into(), "es".into()], ..Default::default() },
            Extra { author: "a\nb".into(), ..Default::default() },
            Extra { license_url: "http://x.test/".into(), ..Default::default() },
            Extra { duration: 99_999_999, ..Default::default() },
        ] {
            assert!(stream_message_ex(&ref_src(&fh, &sh), &meta, 1, &bad).is_err(), "{bad:?}");
        }
        assert!(license_info("by-nc-nd").is_some() && license_info("pd").is_some() && license_info("zzz").is_none());
        assert!(license_info("by").unwrap().1.starts_with("https://creativecommons.org/"));
    }

    use super::*;

    #[test]
    fn aendern_behaelt_den_rest() {
        let fh = [7u8; 48];
        let sh = [8u8; 48];
        let src = Source { file_hash: &fh, sd_hash: &sh, file_name: "a.mp4", size: 10, media_type: "video/mp4" };
        let old = stream_message(&src, &Meta { title: "Alt", description: "alte Beschreibung", thumbnail_url: "https://x.test/a.jpg", tags: vec!["eins".into(), "zwei".into()] }, 1234).unwrap();
        let new = edit_message(&old, &Meta { title: "Neu", description: "", thumbnail_url: "https://x.test/a.jpg", tags: vec!["drei".into()] }).unwrap();
        let again = stream_message(&src, &Meta { title: "Neu", description: "", thumbnail_url: "https://x.test/a.jpg", tags: vec!["drei".into()] }, 1234).unwrap();
        assert_eq!(new, again);
        // ohne Änderung bleibt alles gleich
        let same = edit_message(&old, &Meta { title: "Alt", description: "alte Beschreibung", thumbnail_url: "https://x.test/a.jpg", tags: vec!["eins".into(), "zwei".into()] }).unwrap();
        assert_eq!(same, old);
        // unbekanntes Feld (z. B. Sprache, Feld 12) bleibt erhalten
        let mut with_lang = old.clone();
        put_bytes(12, b"de", &mut with_lang);
        let e = edit_message(&with_lang, &Meta { title: "Neu", description: "", thumbnail_url: "", tags: vec![] }).unwrap();
        assert!(e.windows(2).any(|w| w == b"de"));
        // Fehler
        assert!(edit_message(&old, &Meta { title: " ", description: "", thumbnail_url: "", tags: vec![] }).is_err());
        assert!(edit_message(&[0x42, 0x01], &Meta { title: "x", description: "", thumbnail_url: "", tags: vec![] }).is_err());
        assert!(edit_message(&old[..old.len() - 3], &Meta { title: "x", description: "", thumbnail_url: "", tags: vec![] }).is_err());
    }

    #[test]
    fn aenderungen_stimmen_mit_lbry_sdk_ueberein() {
        // Zeilen: Art, alt (hex), Titel, Beschreibung (\n=\\n), Bild, Tags, Preis, Lizenz, Datei, Einträge, neu (hex). „-“ = unverändert
        let (mut n, mut lang) = (0, 0);
        for l in include_str!("edit_vectors.txt").lines() {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 11, "{l}");
            let (old, desc) = (crate::claim::from_hex(f[1]).unwrap(), f[3].replace("\\n", "\n"));
            let meta = Meta { title: f[2], description: &desc, thumbnail_url: f[4], tags: parse_tags(f[5]) };
            let mut m = if f[0] == "collection" { collection_edit_message(&old, Some(&f[9].split(',').map(|x| x.to_string()).collect::<Vec<_>>()), &meta).unwrap() } else { edit_message(&old, &meta).unwrap() };
            if f[6] == "0" {
                m = with_fee(&m, None).unwrap();
            } else if f[6] != "-" {
                let p: Vec<&str> = f[6].split(':').collect();
                m = with_fee(&m, Some(&crate::claim::Fee { currency: p[0].parse().unwrap(), amount: p[1].parse().unwrap(), address: crate::claim::from_hex(p[2]).unwrap() })).unwrap();
            }
            if let Some((name, url)) = f[7].split_once('|') {
                m = with_license(&m, name, url).unwrap();
            }
            if f[8] != "-" {
                let p: Vec<&str> = f[8].split('|').collect();
                let x = |i: usize| p[i].parse().unwrap();
                m = with_file(&m, &Source { file_hash: &[0x77; 48], sd_hash: &[0x88; 48], file_name: p[0], size: p[1].parse().unwrap(), media_type: p[2] }, x(3), x(4), x(5)).unwrap();
            }
            assert_eq!(crate::claim::to_hex(&m), f[10], "{l}");
            assert!(is_ordered(&old) && is_ordered(&m));
            lang += crate::claim::decode_value(&[&[0u8][..], &m].concat()).unwrap().languages.len();
            n += 1;
        }
        assert!(n == 52 && lang > 20, "{n} {lang}");
        // So schrieb es 0.8.1: die Sprache vor dem Titel, der Preis hinter dem Video
        let mut bad = Vec::new();
        put_bytes(1, &[0x28, 1], &mut bad);
        put_bytes(12, &[8, 34], &mut bad);
        put_bytes(8, b"T", &mut bad);
        assert!(!is_ordered(&bad));
        let fixed = edit_message(&bad, &Meta { title: "T", description: "", thumbnail_url: "", tags: vec![] }).unwrap();
        assert!(is_ordered(&fixed) && fixed.len() == bad.len());
        let mut bad = Vec::new();
        put_bytes(1, &[0x5a, 2, 8, 1, 0x32, 2, 8, 1], &mut bad);
        assert!(!is_ordered(&bad) && is_ordered(&map_stream(&bad, |_| ()).unwrap()));
    }

    /// Odysee und LBRY Desktop erlauben längere Texte und mehr Tags. Wer nur den Titel ändert, darf davon nichts verlieren.
    #[test]
    fn fremde_angaben_bleiben_beim_aendern() {
        let info = |m: &[u8]| info_of(m).unwrap();
        let src = Source { file_hash: &[1; 48], sd_hash: &[2; 48], file_name: "a.mp4", size: 1, media_type: "video/mp4" };
        let mut old = stream_message(&src, &Meta { title: "Alt", description: "", thumbnail_url: "", tags: vec![] }, 5).unwrap();
        let long = "Zeile\tä\r\n".repeat(300);
        let tags: Vec<String> = ["a", "b", "c", "d", "e", "f", "c:members-only", "C:Groß, mit Komma"].map(String::from).to_vec();
        put_bytes(9, long.as_bytes(), &mut old);
        put_bytes(10, &[&[0x2a, 9][..], b"lbry://x#"].concat(), &mut old);
        tags.iter().for_each(|t| put_bytes(11, t.as_bytes(), &mut old));
        assert_eq!((info(&old).description.chars().count(), info(&old).tags.len()), (2700, 8));
        // Nur der Titel ist neu: Text, Bild und Tags stehen danach genau so da
        let was = info(&old);
        let new = info(&edit_message(&old, &Meta { title: "Neu", description: &was.description, thumbnail_url: &was.thumbnail_url, tags: keep_tags(&was.tags.join(", "), &was.tags) }).unwrap());
        assert_eq!((new.title.as_str(), &new.description, new.thumbnail_url.as_str(), &new.tags), ("Neu", &long, "lbry://x#", &tags));
        // Der Text darf so lang bleiben, wie er war, aber nicht länger werden. Neue Steuerzeichen gibt es nicht
        let go = |d: &str| edit_message(&old, &Meta { title: "Neu", description: d, thumbnail_url: "", tags: vec![] });
        assert!(go(&long[1..]).is_ok() && go(&format!("{}\u{7}", &long[4..])).is_err());
        assert_eq!(go(&format!("{long}x")).unwrap_err(), "Beschreibung zu lang (höchstens 2700 Zeichen)");
        // Bei neuen Einträgen gelten die gewohnten Grenzen
        assert!(stream_message(&src, &Meta { title: "T", description: &long, thumbnail_url: "", tags: vec![] }, 5).is_err());
        // Tags: einer weg, einer dazu, die Schreibweise der alten bleibt
        let old_tags: Vec<String> = ["Musik", "b", "c", "d", "e", "c:unlisted"].map(String::from).to_vec();
        assert_eq!(keep_tags("Musik, c, d, e, c:unlisted, NEU", &old_tags), ["Musik", "c", "d", "e", "c:unlisted", "neu"]);
        assert_eq!(keep_tags("Musik, b, c, d, e, c:unlisted, neu", &old_tags).len(), 6);
        assert_eq!(keep_tags("", &old_tags), Vec::<String>::new());
        // Kanal: dieselbe Regel, auch für eine Website ohne https
        let mut ch = crate::channel::channel_value(&[7u8; 33], "Kanal", "").unwrap()[1..].to_vec();
        put_bytes(9, long.as_bytes(), &mut ch);
        let mut web = parts_of(&ch).unwrap();
        let at = web.iter().position(|x| x.0 == 2).unwrap();
        let mut c2 = inner(&web[at].1).unwrap().to_vec();
        put_bytes(3, b"www.x.test", &mut c2);
        let mut n = Vec::new();
        put_bytes(2, &c2, &mut n);
        web[at].1 = n;
        let ch: Vec<u8> = web.into_iter().flat_map(|x| x.1).collect();
        let c = info(&ch);
        let m = |site: &str| channel_edit_message(&ch, &ChanMeta { title: "Neu", description: &c.description, thumbnail_url: "", cover_url: "", website_url: site, email: "", tags: vec![] });
        assert_eq!((c.website_url.as_str(), info(&m("www.x.test").unwrap()).website_url.as_str()), ("www.x.test", "www.x.test"));
        assert!(m("www.y.test").is_err());
    }

    #[test]
    fn lizenz_schluessel() {
        for k in LICENSES {
            assert_eq!(license_key(license_info(k).unwrap().0), k);
        }
        assert_eq!((license_key(""), license_key("LBRY Inc")), ("", ""));
    }

    #[test]
    fn medientypen_und_namen() {
        assert_eq!(media_type("Film.MP4"), ("video/mp4".into(), "video".into()));
        assert_eq!(media_type("a.webm").0, "video/webm");
        assert_eq!(media_type("a.xyz").0, "application/x-ext-xyz");
        assert_eq!(media_type("noext").0, "application/octet-stream");
        assert_eq!(slug("Mein erstes Video!! (2026)"), "mein-erstes-video-2026");
        assert_eq!(slug("  "), "");
        assert!(stream_name("ok-name_1").is_ok());
        assert!(stream_name("@x").is_err());
        assert!(stream_name("a b").is_err());
        assert!(stream_name("a/b").is_err());
        assert_eq!(parse_tags(" Musik, musik ,Test,,a,b,c,d"), vec!["musik", "test", "a", "b", "c"]);
    }

    #[test]
    fn stimmt_mit_lbry_sdk_ueberein() {
        // Zeilen: titel \t beschr(\n=\\n) \t thumb \t tags(komma) \t name \t size \t media \t release \t message_hex
        let text = include_str!("publish_vectors.txt");
        let (fh, sh) = ([0x11u8; 48], [0x22u8; 48]);
        let mut n = 0;
        for l in text.lines().filter(|l| !l.is_empty()) {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 9, "{l}");
            let tags = parse_tags(f[3]);
            let m = stream_message(&Source { file_hash: &fh, sd_hash: &sh, file_name: f[4], size: f[5].parse().unwrap(), media_type: f[6] }, &Meta { title: f[0], description: &f[1].replace("\\n", "\n"), thumbnail_url: f[2], tags }, f[7].parse().unwrap()).unwrap();
            assert_eq!(crate::claim::to_hex(&m), f[8], "{}", f[0]);
            // und wieder lesbar
            let mut v = vec![0u8];
            v.extend_from_slice(&m);
            let info = crate::claim::decode_value(&v).unwrap();
            assert_eq!(info.kind, "stream");
            assert_eq!(info.title, f[0]);
            assert_eq!(info.sd_hash, "22".repeat(48));
            assert_eq!(info.file_hash, "11".repeat(48));
            assert_eq!(info.file_name, f[4]);
            assert_eq!(info.media_type, f[6]);
            n += 1;
        }
        assert!(n >= 4);
    }

    #[test]
    fn sammlung_wird_gebaut_und_wieder_gelesen() {
        let ids: Vec<String> = vec!["aa".repeat(20), "01".repeat(20), format!("{}ff", "00".repeat(19))];
        let meta = Meta { title: "Meine Liste", description: "Text\nzwei", thumbnail_url: "https://x.y/a.jpg", tags: vec!["musik".to_string()] };
        let m = collection_message(&ids, &meta).unwrap();
        let mut v = vec![0u8];
        v.extend_from_slice(&m);
        let i = crate::claim::decode_value(&v).unwrap();
        assert_eq!(i.kind, "collection");
        assert_eq!(i.title, "Meine Liste");
        assert_eq!(i.description, "Text\nzwei");
        assert_eq!(i.thumbnail_url, "https://x.y/a.jpg");
        assert_eq!(i.tags, vec!["musik".to_string()]);
        assert_eq!(i.collection_ids, ids);
        assert_eq!(i.collection_type, 0);
        // Das erste Feld ist die Sammlung (3), nicht der Repost (4)
        assert_eq!(m[0], 0x1a);
        assert!(collection_message(&[], &meta).is_err());
        assert!(collection_message(&["zz".repeat(20)], &meta).is_err());
        assert!(collection_message(&[ids[0].clone(), ids[0].clone()], &meta).is_err());
        let many: Vec<String> = (0..201).map(|n| format!("{:040x}", n + 1)).collect();
        assert!(collection_message(&many, &meta).is_err());
        let ok200: Vec<String> = (0..200).map(|n| format!("{:040x}", n + 1)).collect();
        let big = collection_message(&ok200, &meta).unwrap();
        assert!(big.len() < 6000, "{}", big.len());
    }

    #[test]
    fn signatur_pruefbar() {
        use crate::lbrykeys::{ecdsa_sign_compact, ecdsa_verify_compact, public_from_private};
        let sk = [7u8; 32];
        let pk = public_from_private(&sk).unwrap();
        let msg = b"nachricht".to_vec();
        let d = signing_digest(&[3u8; 32], &[9u8; 20], &msg);
        let sig = ecdsa_sign_compact(&sk, &d).unwrap();
        assert!(ecdsa_verify_compact(&pk, &d, &sig));
        let d2 = signing_digest(&[4u8; 32], &[9u8; 20], &msg);
        assert!(!ecdsa_verify_compact(&pk, &d2, &sig));
        let v = signed_value(&[9u8; 20], &sig, &msg);
        assert_eq!(v.len(), signed_len(&msg));
        let mut v2 = v.clone();
        v2.truncate(85);
        assert_eq!(&v[..1], &[1]);
    }

    #[test]
    fn kanal_aendern() {
        let pk = [7u8; 33];
        let v0 = crate::channel::channel_value(&pk, "Alt", "alte Beschreibung").unwrap();
        let m = ChanMeta { title: "Neu", description: "Text\nzwei", thumbnail_url: "https://x.test/a.jpg", cover_url: "https://x.test/b.jpg", website_url: "https://x.test", email: "a@b.de", tags: parse_tags("Eins, zwei") };
        let new = channel_edit_message(&v0[1..], &m).unwrap();
        let mut full = vec![0u8];
        full.extend_from_slice(&new);
        let i = crate::claim::decode_value(&full).unwrap();
        assert_eq!(i.kind, "channel");
        assert_eq!(i.public_key.as_deref(), Some(&pk[..]));
        assert_eq!((i.title.as_str(), i.description.as_str()), ("Neu", "Text\nzwei"));
        assert_eq!((i.thumbnail_url.as_str(), i.cover_url.as_str(), i.website_url.as_str(), i.email.as_str()), ("https://x.test/a.jpg", "https://x.test/b.jpg", "https://x.test", "a@b.de"));
        assert_eq!(i.tags, vec!["eins", "zwei"]);
        // nochmal ändern (alles leeren): Schlüssel bleibt, Rest weg, kein Müll bleibt hängen
        let m2 = ChanMeta { title: "", description: "", thumbnail_url: "", cover_url: "", website_url: "", email: "", tags: vec![] };
        let again = channel_edit_message(&new, &m2).unwrap();
        assert_eq!(again, v0[1..].iter().copied().take(0).chain(crate::channel::channel_value(&pk, "", "").unwrap()[1..].iter().copied()).collect::<Vec<u8>>());
        // gleiche Angaben zweimal ergeben gleiche Bytes
        assert_eq!(channel_edit_message(&new, &m).unwrap(), new);
        std::fs::write(std::env::temp_dir().join("chan_edit.hex"), crate::claim::to_hex(&full)).unwrap();
    }

    #[test]
    fn kanal_pruefung() {
        let pk = [7u8; 33];
        let v0 = crate::channel::channel_value(&pk, "T", "").unwrap();
        let ok = ChanMeta { title: "T", description: "", thumbnail_url: "", cover_url: "", website_url: "", email: "", tags: vec![] };
        assert!(channel_edit_message(&v0[1..], &ok).is_ok());
        for (c, w, e, t) in [("ftp://x", "", "", ""), ("", "javascript:alert(1)", "", ""), ("", "", "keine mail", ""), ("https://a b", "", "", ""), ("", "", "", "a\u{7}b")] {
            let m = ChanMeta { title: t, description: "", thumbnail_url: "", cover_url: c, website_url: w, email: e, tags: vec![] };
            assert!(channel_edit_message(&v0[1..], &m).is_err(), "{c}{w}{e}{t}");
        }
        // Stream-Claim ist kein Kanal
        let s = stream_message(&Source { file_hash: &[1; 48], sd_hash: &[2; 48], file_name: "a.mp4", size: 1, media_type: "video/mp4" }, &Meta { title: "T", description: "", thumbnail_url: "", tags: vec![] }, 1).unwrap();
        assert!(channel_edit_message(&s, &ok).is_err());
    }
}
