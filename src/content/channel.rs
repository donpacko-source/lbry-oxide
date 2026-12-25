//! Kanal-Claims (`@name`) bauen: Namensprüfung, Protobuf-Wert, Claim-Skript.
//! Ein Kanal ist ein Claim mit einem öffentlichen Schlüssel (33 Byte, komprimiert). Spätere Veröffentlichungen
//! werden mit dem zugehörigen privaten Schlüssel signiert. Der Schlüssel kommt aus der Wallet (Pfad 2/n,
//! genauso wie beim lbry-sdk), die 12 Wörter sind also das einzige nötige Backup.

pub const NAME_MAX: usize = 255;
pub const MIN_BID: u64 = 100_000; // 0,001 LBC
pub const TITLE_MAX: usize = 120;
pub const DESC_MAX: usize = 600;

/// Zeichen, die in Namen nicht vorkommen dürfen (wie in der URL-Regel des lbry-sdk).
pub(crate) fn bad_char(c: char) -> bool {
    "=&#:$@%?;\"/\\<>%{}|^~`[]".contains(c) || (c as u32) <= 0x20 || (0xD800..=0xDFFF).contains(&(c as u32)) || c as u32 == 0xFFFE || c as u32 == 0xFFFF || c == '\u{7f}'
}

/// Prüft `@name` (mit oder ohne @) und gibt den vollen Namen zurück.
pub fn channel_name(input: &str) -> Result<String, String> {
    let t = input.trim();
    let body = t.strip_prefix('@').unwrap_or(t);
    if body.is_empty() {
        return Err("Name fehlt".into());
    }
    if let Some(c) = body.chars().find(|c| bad_char(*c)) {
        return Err(format!("Zeichen {:?} ist in Namen nicht erlaubt", c));
    }
    let full = format!("@{body}");
    if full.len() > NAME_MAX {
        return Err("Name zu lang (höchstens 255 Byte)".into());
    }
    Ok(full)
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

/// Wert eines unsignierten Kanal-Claims: Version 0 plus Protobuf (Kanal, Titel, Beschreibung).
pub fn channel_value(public_key: &[u8; 33], title: &str, description: &str) -> Result<Vec<u8>, String> {
    if title.len() > TITLE_MAX * 4 || title.chars().count() > TITLE_MAX {
        return Err(format!("Titel zu lang (höchstens {TITLE_MAX} Zeichen)"));
    }
    if description.chars().count() > DESC_MAX {
        return Err(format!("Beschreibung zu lang (höchstens {DESC_MAX} Zeichen)"));
    }
    if title.chars().chain(description.chars()).any(|c| c.is_control() && c != '\n') {
        return Err("Titel/Beschreibung enthalten Steuerzeichen".into());
    }
    let mut ch = Vec::new();
    put_bytes(1, public_key, &mut ch);
    let mut v = vec![0u8];
    put_bytes(2, &ch, &mut v);
    if !title.is_empty() {
        put_bytes(8, title.as_bytes(), &mut v);
    }
    if !description.is_empty() {
        put_bytes(9, description.as_bytes(), &mut v);
    }
    Ok(v)
}

fn push(out: &mut Vec<u8>, d: &[u8]) {
    let n = d.len();
    if n <= 75 {
        out.push(n as u8);
    } else if n <= 255 {
        out.extend_from_slice(&[0x4c, n as u8]);
    } else if n <= 65535 {
        out.push(0x4d);
        out.extend_from_slice(&(n as u16).to_le_bytes());
    } else {
        out.push(0x4e);
        out.extend_from_slice(&(n as u32).to_le_bytes());
    }
    out.extend_from_slice(d);
}

/// OP_CLAIM_NAME <name> <wert> OP_2DROP OP_DROP + Zahlungsskript (P2PKH).
pub fn claim_name_script(name: &str, value: &[u8], pay_script: &[u8]) -> Vec<u8> {
    let mut s = vec![0xb5];
    push(&mut s, name.as_bytes());
    push(&mut s, value);
    s.extend_from_slice(&[0x6d, 0x75]);
    s.extend_from_slice(pay_script);
    s
}

/// OP_SUPPORT_CLAIM <name> <claim_id> OP_2DROP OP_DROP + Zahlungsskript. `claim_id` in Anzeige-Reihenfolge (40 Hex);
/// im Skript steht sie wie im lbry-sdk umgekehrt (interne Reihenfolge).
pub fn support_script(name: &str, claim_id: &str, pay_script: &[u8]) -> Result<Vec<u8>, String> {
    let mut id = crate::claim::from_hex(claim_id.trim()).map_err(|_| "Claim-ID ungültig".to_string())?;
    if id.len() != 20 {
        return Err("Claim-ID muss 40 Hex-Zeichen haben".into());
    }
    if name.is_empty() || name.len() > 255 || name.chars().any(|c| c.is_control()) {
        return Err("Claim-Name ungültig".into());
    }
    if pay_script.is_empty() {
        return Err("Zahlungsskript fehlt".into());
    }
    id.reverse();
    let mut s = vec![0xb6];
    push(&mut s, name.as_bytes());
    push(&mut s, &id);
    s.extend_from_slice(&[0x6d, 0x75]);
    s.extend_from_slice(pay_script);
    Ok(s)
}

/// OP_UPDATE_CLAIM <name> <claim_id> <wert> OP_2DROP OP_2DROP + Zahlungsskript. `claim_id` in Anzeige-Reihenfolge (40 Hex),
/// im Skript umgekehrt (interne Reihenfolge).
pub fn update_script(name: &str, claim_id: &str, value: &[u8], pay_script: &[u8]) -> Result<Vec<u8>, String> {
    let mut id = crate::claim::from_hex(claim_id.trim()).map_err(|_| "Claim-ID ungültig".to_string())?;
    if id.len() != 20 {
        return Err("Claim-ID muss 40 Hex-Zeichen haben".into());
    }
    if name.is_empty() || name.len() > 255 || name.chars().any(|c| c.is_control()) {
        return Err("Claim-Name ungültig".into());
    }
    if value.is_empty() || pay_script.is_empty() {
        return Err("Wert oder Zahlungsskript fehlt".into());
    }
    id.reverse();
    let mut s = vec![0xb7];
    push(&mut s, name.as_bytes());
    push(&mut s, &id);
    push(&mut s, value);
    s.extend_from_slice(&[0x6d, 0x6d]);
    s.extend_from_slice(pay_script);
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn namen() {
        assert_eq!(channel_name("yourmum").unwrap(), "@yourmum");
        assert_eq!(channel_name(" @Yourmum ").unwrap(), "@Yourmum");
        assert!(channel_name("@").is_err());
        assert!(channel_name("a b").is_err());
        assert!(channel_name("a/b").is_err());
        assert!(channel_name("a#b").is_err());
        assert!(channel_name("a@b").is_err());
        assert!(channel_name("ä-ö_1").is_ok());
        assert!(channel_name(&"x".repeat(255)).is_err());
        assert!(channel_name(&"x".repeat(254)).is_ok());
    }

    #[test]
    fn stimmt_mit_lbry_sdk_ueberein() {
        // Zeilen: name \t pubkey_hex \t title \t desc \t pay_script_hex \t value_hex \t script_hex
        let text = include_str!("channel_vectors.txt");
        let mut n = 0;
        for l in text.lines().filter(|l| !l.is_empty()) {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 7, "{l}");
            let pk = crate::claim::from_hex(f[1]).unwrap();
            let mut a = [0u8; 33];
            a.copy_from_slice(&pk);
            let v = channel_value(&a, f[2], &f[3].replace("\\n", "\n")).unwrap();
            assert_eq!(crate::claim::to_hex(&v), f[5], "Wert {}", f[0]);
            let s = claim_name_script(f[0], &v, &crate::claim::from_hex(f[4]).unwrap());
            assert_eq!(crate::claim::to_hex(&s), f[6], "Skript {}", f[0]);
            // und wieder lesbar
            let cs = crate::claim::parse_claim_script(&s).unwrap();
            assert_eq!(cs.name, f[0]);
            let info = crate::claim::decode_value(&cs.value).unwrap();
            assert_eq!(info.kind, "channel");
            assert_eq!(info.public_key.unwrap(), pk);
            assert_eq!(info.title, f[2]);
            n += 1;
        }
        assert!(n >= 4);
    }

    #[test]
    fn support_skript_aufbau_und_rueckweg() {
        let pay = crate::claim::from_hex("76a914673b8c74c4ed4f0d256948eafc5d24954afcab6888ac").unwrap();
        let id = "74e9985de8bb74aa370f379f0c67cbc7efd2648a";
        let s = support_script("repostan#4", id, &pay).unwrap();
        // feste Gestalt: OP_SUPPORT_CLAIM, Name, 20 Byte ID (umgekehrt), OP_2DROP OP_DROP, Zahlungsskript
        assert_eq!(s[0], 0xb6);
        assert_eq!(s[1] as usize, "repostan#4".len());
        let at = 2 + "repostan#4".len();
        assert_eq!(s[at], 20);
        let mut rev = crate::claim::from_hex(id).unwrap();
        rev.reverse();
        assert_eq!(&s[at + 1..at + 21], &rev[..]);
        assert_eq!(&s[at + 21..at + 23], &[0x6d, 0x75]);
        assert_eq!(&s[at + 23..], &pay[..]);
        let cs = crate::claim::parse_claim_script(&s).unwrap();
        assert_eq!(cs.kind, crate::claim::ScriptKind::Support);
        assert_eq!(cs.name, "repostan#4");
        assert_eq!(cs.claim_id.unwrap().to_vec(), rev);
        assert_eq!(cs.pay, pay);
        assert!(cs.value.is_empty());
        // ungültige Eingaben
        assert!(support_script("x", "zz", &pay).is_err());
        assert!(support_script("x", &id[2..], &pay).is_err());
        assert!(support_script("", id, &pay).is_err());
        assert!(support_script("x", id, &[]).is_err());
    }
}
