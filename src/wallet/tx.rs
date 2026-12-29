//! Transaktionen (Legacy-Format ohne Segwit, wie LBRY): lesen, bauen, signieren, prüfen.
//! Nur einfache Zahlungen von Standard-Adressen (P2PKH) an P2PKH/P2SH-Adressen.
//! Alle Beträge in Dewies (1 LBC = 100 000 000).
#![allow(dead_code)]

use crate::claim::{sha256d, to_hex};
use crate::lbrykeys::{b58check_decode, ecdsa_sign, ecdsa_verify, hash160};

pub const DEWIES: u64 = 100_000_000;
pub const DUST: u64 = 10_000;
pub const MAX_FEE: u64 = 5_000_000; // 0,05 LBC
pub const SIGHASH_ALL: u32 = 1;

#[derive(Clone, Debug, PartialEq)]
pub struct TxIn {
    pub prev_txid: [u8; 32], // interne Reihenfolge (wie auf der Leitung)
    pub vout: u32,
    pub script_sig: Vec<u8>,
    pub sequence: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TxOut {
    pub value: u64,
    pub script: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tx {
    pub version: i32,
    pub inputs: Vec<TxIn>,
    pub outputs: Vec<TxOut>,
    pub locktime: u32,
}

fn put_varint(o: &mut Vec<u8>, n: u64) {
    if n < 0xfd {
        o.push(n as u8);
    } else if n <= 0xffff {
        o.push(0xfd);
        o.extend_from_slice(&(n as u16).to_le_bytes());
    } else if n <= 0xffff_ffff {
        o.push(0xfe);
        o.extend_from_slice(&(n as u32).to_le_bytes());
    } else {
        o.push(0xff);
        o.extend_from_slice(&n.to_le_bytes());
    }
}

struct R<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> R<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        if n > self.b.len() - self.i {
            return Err("Transaktion abgeschnitten".into());
        }
        let s = &self.b[self.i..self.i + n];
        self.i += n;
        Ok(s)
    }
    fn u32(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn varint(&mut self) -> Result<u64, String> {
        let f = self.take(1)?[0];
        Ok(match f {
            0xfd => u16::from_le_bytes(self.take(2)?.try_into().unwrap()) as u64,
            0xfe => u32::from_le_bytes(self.take(4)?.try_into().unwrap()) as u64,
            0xff => u64::from_le_bytes(self.take(8)?.try_into().unwrap()),
            n => n as u64,
        })
    }
}

impl Tx {
    pub fn parse(raw: &[u8]) -> Result<Tx, String> {
        let mut r = R { b: raw, i: 0 };
        let version = r.u32()? as i32;
        let n_in = r.varint()?;
        if n_in == 0 || n_in > 5000 {
            return Err("unplausible Eingabenzahl".into());
        }
        let mut inputs = Vec::new();
        for _ in 0..n_in {
            let mut prev = [0u8; 32];
            prev.copy_from_slice(r.take(32)?);
            let vout = r.u32()?;
            let l = r.varint()? as usize;
            let script_sig = r.take(l)?.to_vec();
            let sequence = r.u32()?;
            inputs.push(TxIn { prev_txid: prev, vout, script_sig, sequence });
        }
        let n_out = r.varint()?;
        if n_out > 5000 {
            return Err("unplausible Ausgabenzahl".into());
        }
        let mut outputs = Vec::new();
        for _ in 0..n_out {
            let value = u64::from_le_bytes(r.take(8)?.try_into().unwrap());
            let l = r.varint()? as usize;
            outputs.push(TxOut { value, script: r.take(l)?.to_vec() });
        }
        let locktime = r.u32()?;
        if r.i != raw.len() {
            return Err("Daten nach der Transaktion".into());
        }
        Ok(Tx { version, inputs, outputs, locktime })
    }

    pub fn serialize(&self) -> Vec<u8> {
        let mut o = Vec::new();
        o.extend_from_slice(&self.version.to_le_bytes());
        put_varint(&mut o, self.inputs.len() as u64);
        for i in &self.inputs {
            o.extend_from_slice(&i.prev_txid);
            o.extend_from_slice(&i.vout.to_le_bytes());
            put_varint(&mut o, i.script_sig.len() as u64);
            o.extend_from_slice(&i.script_sig);
            o.extend_from_slice(&i.sequence.to_le_bytes());
        }
        put_varint(&mut o, self.outputs.len() as u64);
        for t in &self.outputs {
            o.extend_from_slice(&t.value.to_le_bytes());
            put_varint(&mut o, t.script.len() as u64);
            o.extend_from_slice(&t.script);
        }
        o.extend_from_slice(&self.locktime.to_le_bytes());
        o
    }

    /// Transaktions-ID in der üblichen (umgedrehten) Hex-Schreibweise.
    pub fn txid(&self) -> String {
        txid_of(&self.serialize())
    }

    /// Legacy-Signaturhash (SIGHASH_ALL) für Eingabe `idx`; `script_code` ist das Skript der ausgegebenen Münze.
    pub fn sighash_all(&self, idx: usize, script_code: &[u8]) -> [u8; 32] {
        let mut c = self.clone();
        for (n, i) in c.inputs.iter_mut().enumerate() {
            i.script_sig = if n == idx { script_code.to_vec() } else { Vec::new() };
        }
        let mut d = c.serialize();
        d.extend_from_slice(&SIGHASH_ALL.to_le_bytes());
        sha256d(&d)
    }
}

pub fn txid_of(raw: &[u8]) -> String {
    let mut h = sha256d(raw);
    h.reverse();
    to_hex(&h)
}

pub fn txid_bytes(txid_hex: &str) -> Result<[u8; 32], String> {
    let mut v = crate::claim::from_hex(txid_hex)?;
    if v.len() != 32 {
        return Err("txid hat nicht 32 Byte".into());
    }
    v.reverse();
    let mut a = [0u8; 32];
    a.copy_from_slice(&v);
    Ok(a)
}

fn push_data(o: &mut Vec<u8>, d: &[u8]) {
    assert!(d.len() < 0x4c);
    o.push(d.len() as u8);
    o.extend_from_slice(d);
}

/// Bereinigt eine eingegebene Adresse: Leerzeichen und Umbrüche weg. Macht die Handy-Tastatur den ersten
/// Buchstaben groß (B/R statt b/r), wird er zurückgesetzt, aber nur wenn danach die Prüfsumme stimmt.
pub fn normalize_address(input: &str) -> Result<String, String> {
    let s: String = input.chars().filter(|c| !c.is_whitespace()).collect();
    let s = s.strip_prefix("lbry:").unwrap_or(&s).to_string();
    if s.is_empty() {
        return Err("Keine Adresse eingegeben".into());
    }
    if b58check_decode(&s).is_ok() {
        return Ok(s);
    }
    if s.starts_with('B') || s.starts_with('R') {
        let fixed = format!("{}{}", s[..1].to_lowercase(), &s[1..]);
        if b58check_decode(&fixed).is_ok() {
            return Ok(fixed);
        }
    }
    if s.chars().any(|c| matches!(c, '0' | 'O' | 'I' | 'l')) {
        return Err("Adresse enthält ein Zeichen, das es in Adressen nicht gibt (0, O, I oder l). Bitte noch einmal kopieren.".into());
    }
    Err("Adresse ungültig (Prüfsumme stimmt nicht). Bitte genau kopieren, Groß- und Kleinschreibung zählt.".into())
}

/// Skript für eine Zielanschrift: P2PKH (0x55) oder P2SH (0x7a).
pub fn script_for_address(addr: &str) -> Result<Vec<u8>, String> {
    let addr = normalize_address(addr)?;
    let p = b58check_decode(&addr).map_err(|_| "Adresse ungültig (Prüfsumme)".to_string())?;
    if p.len() != 21 {
        return Err("Adresse hat falsche Länge".into());
    }
    let h = &p[1..];
    match p[0] {
        0x55 => {
            let mut s = vec![0x76, 0xa9, 0x14];
            s.extend_from_slice(h);
            s.extend_from_slice(&[0x88, 0xac]);
            Ok(s)
        }
        0x7a => {
            let mut s = vec![0xa9, 0x14];
            s.extend_from_slice(h);
            s.push(0x87);
            Ok(s)
        }
        _ => Err("Das ist keine LBRY-Adresse (sie beginnt mit b)".into()),
    }
}

/// Ist das Skript ein einfaches P2PKH? Gibt den Hash160 zurück.
pub fn p2pkh_hash(script: &[u8]) -> Option<[u8; 20]> {
    if script.len() == 25 && script[..3] == [0x76, 0xa9, 0x14] && script[23..] == [0x88, 0xac] {
        let mut h = [0u8; 20];
        h.copy_from_slice(&script[3..23]);
        Some(h)
    } else {
        None
    }
}

/// Hash160 des Schlüssels, der diesen Ausgang ausgeben darf: einfaches P2PKH, oder ein SUPPORT mit P2PKH dahinter.
/// Claims und Updates (Kanäle, Videos) zählen bewusst nicht: die lassen sich so nie aus Versehen ausgeben.
pub fn spend_hash(script: &[u8]) -> Option<[u8; 20]> {
    if let Some(h) = p2pkh_hash(script) {
        return Some(h);
    }
    if script.first() != Some(&0xb6) {
        return None;
    }
    let cs = crate::claim::parse_claim_script(script).ok()?;
    if cs.kind != crate::claim::ScriptKind::Support {
        return None;
    }
    p2pkh_hash(&cs.pay)
}

/// Wie `spend_hash`, erlaubt zusätzlich Claims und Updates (nur für das bewusste Löschen eigener Claims).
pub fn spend_hash_claims(script: &[u8]) -> Option<[u8; 20]> {
    if let Some(h) = p2pkh_hash(script) {
        return Some(h);
    }
    if !matches!(script.first(), Some(0xb5) | Some(0xb6) | Some(0xb7)) {
        return None;
    }
    let cs = crate::claim::parse_claim_script(script).ok()?;
    p2pkh_hash(&cs.pay)
}

/// Eine eigene, ausgebbare Münze. `value` und `script` stammen aus der geprüften Vortransaktion.
#[derive(Clone, Debug)]
pub struct Coin {
    pub txid: String,
    pub vout: u32,
    pub value: u64,
    pub script: Vec<u8>,
    pub chain: u32,
    pub index: u32,
}

/// Prüft, dass `raw` wirklich die Transaktion `txid` ist, und liest Wert und Skript der Ausgabe `vout`.
pub fn coin_from_prev(raw: &[u8], txid: &str, vout: u32) -> Result<(u64, Vec<u8>), String> {
    if txid_of(raw) != txid.to_lowercase() {
        return Err("Vortransaktion passt nicht zur ID (Server lügt oder Fehler)".into());
    }
    let t = Tx::parse(raw)?;
    let o = t.outputs.get(vout as usize).ok_or("Ausgabe nicht vorhanden")?;
    Ok((o.value, o.script.clone()))
}

pub struct Draft {
    pub coins: Vec<Coin>,
    pub to_script: Vec<u8>,
    pub amount: u64,
    pub change: u64,
    pub change_script: Vec<u8>,
    pub fee: u64,
    /// Zusätzlicher Ausgang ohne Betrag direkt nach der Zahlung (Kaufbeleg), sonst leer.
    pub data: Option<Vec<u8>>,
}

/// "1.5" -> 150000000 Dewies, ohne Gleitkomma. Höchstens 8 Nachkommastellen.
pub fn parse_lbc(s: &str) -> Result<u64, String> {
    let s = s.trim().replace(',', ".");
    let (whole, frac) = match s.split_once('.') {
        Some((w, f)) => (w, f),
        None => (s.as_str(), ""),
    };
    if whole.is_empty() && frac.is_empty() || !whole.chars().all(|c| c.is_ascii_digit()) || !frac.chars().all(|c| c.is_ascii_digit()) {
        return Err("Betrag ungültig".into());
    }
    if frac.len() > 8 || whole.len() > 10 {
        return Err("Betrag ungültig (max. 8 Nachkommastellen)".into());
    }
    let w: u64 = if whole.is_empty() { 0 } else { whole.parse().map_err(|_| "Betrag ungültig".to_string())? };
    let f: u64 = if frac.is_empty() { 0 } else { format!("{frac:0<8}").parse().map_err(|_| "Betrag ungültig".to_string())? };
    w.checked_mul(DEWIES).and_then(|x| x.checked_add(f)).ok_or_else(|| "Betrag zu groß".to_string())
}


/// Bekannte Transaktionen für die Verlaufsrechnung: ID (interne Reihenfolge) -> Ausgaben.
pub type Known = std::collections::HashMap<[u8; 32], Vec<TxOut>>;

pub struct Summary {
    /// Änderung des eigenen freien Guthabens (Dewies, mit Vorzeichen).
    pub net: i64,
    /// Gebühr, nur wenn alle Eingaben bekannt sind.
    pub fee: Option<u64>,
    /// Trinkgeld: gehört dem Wallet, bleibt aber am Eintrag gebunden, bis man es zurückholt. In `net` zählt es erst dann.
    pub tip: u64,
    pub kind: &'static str,
}

/// Wertet eine Transaktion aus Sicht des Wallets aus. Eigene Eingaben stammen immer aus Transaktionen des Wallets, die Ausgaben dazu
/// müssen in `known` stehen, sonst fehlt der Betrag auf der Seite der Ausgaben.
pub fn summarize(tx: &Tx, own: &std::collections::HashSet<Vec<u8>>, known: &Known) -> Summary {
    let coinbase = tx.inputs.iter().all(|i| i.prev_txid == [0u8; 32]);
    // Eigener Ausgang mit Einsatz: Eintrag, Kanal oder Unterstützung, das Zahlungsskript steht dahinter
    let bound = |s: &[u8]| matches!(s.first(), Some(0xb5..=0xb7)) && crate::claim::parse_claim_script(s).is_ok_and(|c| own.contains(&c.pay));
    let mut received = 0i64;
    let mut sent = 0i64;
    let mut back = false;
    let mut in_total = 0u64;
    let mut all_known = !coinbase;
    for i in &tx.inputs {
        match known.get(&i.prev_txid).and_then(|o| o.get(i.vout as usize)) {
            Some(o) => {
                in_total += o.value;
                if own.contains(&o.script) {
                    sent += o.value as i64;
                } else if bound(&o.script) {
                    back = true;
                }
            }
            None => all_known = false,
        }
    }
    let mut out_total = 0u64;
    let mut op = 0u8;
    let mut tip = 0u64;
    let buy = purchase_id(tx).is_some();
    for o in &tx.outputs {
        out_total += o.value;
        if own.contains(&o.script) {
            received += o.value as i64;
        }
        if matches!(o.script.first(), Some(0xb5) | Some(0xb6) | Some(0xb7)) {
            op = o.script[0];
        }
        if sent == 0 && !back && o.script.first() == Some(&0xb6) && bound(&o.script) {
            tip += o.value;
        }
    }
    let net = received - sent;
    let kind = if coinbase {
        "Mining"
    } else {
        match op {
            0xb5 => "Claim",
            0xb6 if tip > 0 => "Trinkgeld",
            0xb6 => "Support",
            0xb7 => "Claim-Update",
            _ if back && sent == 0 && net > 0 => "Zurückgeholt",
            _ if buy && net > 0 => "Verkauf",
            _ if buy && net < 0 => "Kauf",
            _ if net > 0 => "Empfangen",
            _ if net < 0 => "Gesendet",
            _ => "Intern",
        }
    };
    Summary { net, fee: if all_known && in_total >= out_total { Some(in_total - out_total) } else { None }, tip, kind }
}

/// Eintrag, um den es in einer Transaktion geht: Name und Claim-ID aus Unterstützung oder Kaufbeleg (der nennt nur die ID).
pub fn about(tx: &Tx) -> (String, String) {
    let hex = |mut h: [u8; 20]| {
        h.reverse();
        crate::claim::to_hex(&h)
    };
    tx.outputs
        .iter()
        .filter(|o| matches!(o.script.first(), Some(0xb6 | 0xb7)))
        .find_map(|o| crate::claim::parse_claim_script(&o.script).ok().and_then(|c| Some((c.name, hex(c.claim_id?)))))
        .or_else(|| purchase_id(tx).map(|id| (String::new(), id)))
        .unwrap_or_default()
}

/// Skript des Kaufbelegs wie im lbry-sdk: OP_RETURN, 'P', Purchase { claim_hash = 1 } mit der Claim-ID in interner Reihenfolge.
pub fn purchase_script(claim_id: &str) -> Result<Vec<u8>, String> {
    let mut h = crate::claim::from_hex(claim_id)?;
    if h.len() != 20 {
        return Err("Claim-ID ungültig".into());
    }
    h.reverse();
    let mut s = vec![0x6a, 23, b'P', 0x0a, 20];
    s.extend_from_slice(&h);
    Ok(s)
}

/// Claim-ID eines Kaufs. Der Beleg steht immer im zweiten Ausgang, direkt nach der Zahlung.
pub fn purchase_id(tx: &Tx) -> Option<String> {
    let s = &tx.outputs.get(1)?.script;
    if s.len() != 25 || s[..5] != [0x6a, 23, b'P', 0x0a, 20] {
        return None;
    }
    Some(s[5..].iter().rev().map(|b| format!("{b:02x}")).collect())
}

pub fn estimate_size(n_in: usize, n_out: usize) -> u64 {
    (10 + 148 * n_in + 34 * n_out) as u64
}

/// Wählt Münzen aus. `amount = None` sendet alles (ohne Wechselgeld). `rate` in Dewies pro Byte.
pub fn plan(coins: &[Coin], to_script: Vec<u8>, amount: Option<u64>, rate: u64, change_script: Vec<u8>) -> Result<Draft, String> {
    plan_extra(coins, to_script, amount, rate, change_script, 0)
}

/// Wie `plan`, mit `extra` zusätzlichen Bytes für ein größeres Zielskript (z. B. Claim-Skript).
pub fn plan_extra(coins: &[Coin], to_script: Vec<u8>, amount: Option<u64>, rate: u64, change_script: Vec<u8>, extra: u64) -> Result<Draft, String> {
    if rate == 0 || rate > 1000 {
        return Err("Gebührensatz unplausibel".into());
    }
    let mut pool: Vec<Coin> = coins.iter().filter(|c| p2pkh_hash(&c.script).is_some()).cloned().collect();
    pool.sort_by(|a, b| b.value.cmp(&a.value));
    if pool.is_empty() {
        return Err("Keine ausgebbaren Münzen vorhanden".into());
    }
    match amount {
        None => {
            let total: u64 = pool.iter().map(|c| c.value).sum();
            let fee = (estimate_size(pool.len(), 1) + extra) * rate;
            if total <= fee + DUST {
                return Err("Guthaben reicht nicht einmal für die Gebühr".into());
            }
            if fee > MAX_FEE {
                return Err("Gebühr über dem Limit von 0,05 LBC, zu viele kleine Münzen".into());
            }
            Ok(Draft { coins: pool, to_script, amount: total - fee, change: 0, change_script, fee, data: None })
        }
        Some(a) => {
            if a < DUST {
                return Err("Betrag unter dem Minimum (0,0001 LBC)".into());
            }
            let mut chosen: Vec<Coin> = Vec::new();
            let mut sum = 0u64;
            for c in pool {
                chosen.push(c.clone());
                sum += c.value;
                let fee_change = (estimate_size(chosen.len(), 2) + extra) * rate;
                let fee_nochange = (estimate_size(chosen.len(), 1) + extra) * rate;
                if sum >= a + fee_change + DUST {
                    if fee_change > MAX_FEE {
                        return Err("Gebühr über dem Limit von 0,05 LBC".into());
                    }
                    return Ok(Draft { coins: chosen, to_script, amount: a, change: sum - a - fee_change, change_script, fee: fee_change, data: None });
                }
                if sum >= a + fee_nochange {
                    // Rest wäre Staub: geht als Gebühr weg, aber nur wenn winzig
                    let fee = sum - a;
                    if fee > MAX_FEE || fee > fee_nochange + DUST {
                        continue;
                    }
                    return Ok(Draft { coins: chosen, to_script, amount: a, change: 0, change_script, fee, data: None });
                }
            }
            Err("Guthaben reicht nicht (Betrag plus Gebühr)".into())
        }
    }
}

impl Draft {
    pub fn total_in(&self) -> u64 {
        self.coins.iter().map(|c| c.value).sum()
    }

    pub fn unsigned(&self) -> Tx {
        let mut outputs = vec![TxOut { value: self.amount, script: self.to_script.clone() }];
        if let Some(d) = &self.data {
            outputs.push(TxOut { value: 0, script: d.clone() });
        }
        if self.change > 0 {
            outputs.push(TxOut { value: self.change, script: self.change_script.clone() });
        }
        Tx {
            version: 1,
            inputs: self
                .coins
                .iter()
                .map(|c| TxIn { prev_txid: txid_bytes(&c.txid).unwrap_or([0; 32]), vout: c.vout, script_sig: Vec::new(), sequence: 0xffff_ffff })
                .collect(),
            outputs,
            locktime: 0,
        }
    }

    /// Letzte Prüfung vor dem Signieren: Summen stimmen, Gebühr im Rahmen.
    pub fn check(&self) -> Result<(), String> {
        let out: u64 = self.amount + self.change;
        let inp = self.total_in();
        if inp < out || inp - out != self.fee {
            return Err("interne Summenprüfung fehlgeschlagen".into());
        }
        if self.fee > MAX_FEE {
            return Err("Gebühr über dem Limit".into());
        }
        Ok(())
    }

    /// Signiert alle Eingaben. `key_for` liefert zu (chain,index) den privaten Schlüssel.
    /// Jede Signatur wird sofort gegen den öffentlichen Schlüssel geprüft und der Hash160 mit dem Skript verglichen.
    pub fn sign(&self, key_for: &dyn Fn(u32, u32) -> Result<([u8; 32], [u8; 33]), String>) -> Result<Vec<u8>, String> {
        self.sign_inner(key_for, false)
    }

    /// Wie `sign`, darf aber auch Claim- und Update-Ausgänge ausgeben (Claim löschen oder ändern).
    pub fn sign_claims(&self, key_for: &dyn Fn(u32, u32) -> Result<([u8; 32], [u8; 33]), String>) -> Result<Vec<u8>, String> {
        self.sign_inner(key_for, true)
    }

    fn sign_inner(&self, key_for: &dyn Fn(u32, u32) -> Result<([u8; 32], [u8; 33]), String>, allow_claims: bool) -> Result<Vec<u8>, String> {
        self.check()?;
        let mut tx = self.unsigned();
        let mut sigs = Vec::new();
        for (n, c) in self.coins.iter().enumerate() {
            let want = if allow_claims { spend_hash_claims(&c.script) } else { spend_hash(&c.script) }.ok_or("Eingabe ist weder P2PKH noch Support")?;
            let (private, public) = key_for(c.chain, c.index)?;
            if hash160(&public) != want {
                return Err("Schlüssel passt nicht zur Münze".into());
            }
            let h = tx.sighash_all(n, &c.script);
            let mut sig = ecdsa_sign(&private, &h)?;
            if !ecdsa_verify(&public, &h, &sig) {
                return Err("Signaturprüfung fehlgeschlagen".into());
            }
            sig.push(SIGHASH_ALL as u8);
            let mut ss = Vec::new();
            push_data(&mut ss, &sig);
            push_data(&mut ss, &public);
            sigs.push(ss);
        }
        for (i, s) in tx.inputs.iter_mut().zip(sigs) {
            i.script_sig = s;
        }
        let raw = tx.serialize();
        // Gegenprobe: neu einlesen, Struktur und Summen vergleichen
        let back = Tx::parse(&raw)?;
        if back != tx || back.outputs.iter().map(|o| o.value).sum::<u64>() + self.fee != self.total_in() {
            return Err("Gegenprobe der fertigen Transaktion fehlgeschlagen".into());
        }
        Ok(raw)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::lbrykeys::{address_from_public, public_from_private, script_for_public, Account};

    const PHRASE: &str = "carbon smart garage balance margin twelve chest sword toast envelope bottom stomach absent";

    #[test]
    fn verlauf_auswerten() {
        let acct = Account::from_phrase(PHRASE).unwrap();
        let k0 = acct.key(0, 0).unwrap();
        let k1 = acct.key(1, 0).unwrap();
        let s0 = script_for_public(&k0.public);
        let s1 = script_for_public(&k1.public);
        let other = script_for_address(&acct.address(0, 9).unwrap()).unwrap();
        let own: std::collections::HashSet<Vec<u8>> = [s0.clone(), s1.clone()].into_iter().collect();
        let mk_in = |id: [u8; 32], v: u32| TxIn { prev_txid: id, vout: v, script_sig: vec![], sequence: 0xffff_ffff };
        // 1) Empfang aus fremder Quelle (Eingabe unbekannt)
        let rx = Tx { version: 1, inputs: vec![mk_in([5; 32], 0)], outputs: vec![TxOut { value: 3 * DEWIES, script: s0.clone() }], locktime: 0 };
        let mut known = Known::new();
        let a = summarize(&rx, &own, &known);
        assert_eq!((a.net, a.fee, a.kind), (3 * DEWIES as i64, None, "Empfangen"));
        known.insert(txid_bytes(&rx.txid()).unwrap(), rx.outputs.clone());
        // 2) Senden: 1 LBC raus, Wechselgeld zurück, Gebühr 3100
        let sp = Tx { version: 1, inputs: vec![mk_in(txid_bytes(&rx.txid()).unwrap(), 0)], outputs: vec![TxOut { value: DEWIES, script: other.clone() }, TxOut { value: 2 * DEWIES - 3100, script: s1.clone() }], locktime: 0 };
        let b = summarize(&sp, &own, &known);
        assert_eq!((b.net, b.fee, b.kind), (-(DEWIES as i64) - 3100, Some(3100), "Gesendet"));
        // 3) Claim-Ausgabe aus eigenen Mitteln
        let mut cs = vec![0xb5u8, 1, b'x'];
        cs.extend_from_slice(&other);
        let cl = Tx { version: 1, inputs: vec![mk_in(txid_bytes(&rx.txid()).unwrap(), 0)], outputs: vec![TxOut { value: DEWIES, script: cs }, TxOut { value: 2 * DEWIES - 5000, script: s1.clone() }], locktime: 0 };
        assert_eq!(summarize(&cl, &own, &known).kind, "Claim");
        // 4) Mining
        let cb = Tx { version: 1, inputs: vec![mk_in([0; 32], 0xffff_ffff)], outputs: vec![TxOut { value: 1, script: s0.clone() }], locktime: 0 };
        assert_eq!(summarize(&cb, &own, &known).kind, "Mining");
        // 5) Trinkgeld: eine Unterstützung von Fremden an die eigene Adresse. Gebunden, also noch kein freies Guthaben
        let id = "ab".repeat(20);
        let sup = |pay: &[u8]| crate::channel::support_script("video", &id, pay).unwrap();
        let mk = |inputs: Vec<TxIn>, outputs: Vec<(u64, Vec<u8>)>| Tx { version: 1, inputs, outputs: outputs.into_iter().map(|(value, script)| TxOut { value, script }).collect(), locktime: 0 };
        let tip = mk(vec![mk_in([6; 32], 0)], vec![(5 * DEWIES, sup(&s0)), (7, other.clone())]);
        let e = summarize(&tip, &own, &known);
        assert_eq!((e.net, e.tip, e.kind), (0, 5 * DEWIES, "Trinkgeld"));
        assert_eq!(about(&tip), ("video".to_string(), id.clone()));
        // 6) Zurückgeholt: Das Geld wird frei. Es ist kein neuer Eingang
        known.insert(txid_bytes(&tip.txid()).unwrap(), tip.outputs.clone());
        let free = mk(vec![mk_in(txid_bytes(&tip.txid()).unwrap(), 0)], vec![(5 * DEWIES - 200, s1.clone())]);
        let f = summarize(&free, &own, &known);
        assert_eq!((f.net, f.tip, f.fee, f.kind), (5 * DEWIES as i64 - 200, 0, Some(200), "Zurückgeholt"));
        // 7) Eigene Unterstützung für ein eigenes Video ist kein Trinkgeld, fremde für ein fremdes auch nicht
        let mine = mk(vec![mk_in(txid_bytes(&rx.txid()).unwrap(), 0)], vec![(DEWIES, sup(&s0)), (2 * DEWIES - 300, s1.clone())]);
        let g = summarize(&mine, &own, &known);
        assert_eq!((g.net, g.tip, g.kind), (-(DEWIES as i64) - 300, 0, "Support"));
        let s = summarize(&mk(vec![mk_in([6; 32], 0)], vec![(DEWIES, sup(&other))]), &own, &known);
        assert_eq!((s.net, s.tip, s.kind), (0, 0, "Support"));
        // 8) Verkauf: Geld und Kaufbeleg
        let sale = mk(vec![mk_in([6; 32], 0)], vec![(2 * DEWIES, s0.clone()), (0, purchase_script(&id).unwrap())]);
        assert_eq!((summarize(&sale, &own, &known).kind, about(&sale)), ("Verkauf", (String::new(), id)));
    }

    #[test]
    fn adresseingabe_tolerant() {
        let acct = Account::from_phrase(PHRASE).unwrap();
        let a = acct.address(0, 3).unwrap();
        assert_eq!(normalize_address(&format!("  {a}\n")).unwrap(), a);
        assert_eq!(normalize_address(&format!("lbry:{a}")).unwrap(), a);
        // Handy-Tastatur: erster Buchstabe groß
        let up = format!("{}{}", a[..1].to_uppercase(), &a[1..]);
        assert_ne!(up, a);
        assert_eq!(normalize_address(&up).unwrap(), a);
        // sonst nichts "reparieren": ein anderes Zeichen groß -> Fehler
        let mut bad: Vec<char> = a.chars().collect();
        bad[5] = if bad[5].is_ascii_lowercase() { bad[5].to_ascii_uppercase() } else { bad[5].to_ascii_lowercase() };
        let bad: String = bad.into_iter().collect();
        assert!(normalize_address(&bad).is_err());
        assert!(normalize_address("").is_err());
        assert!(normalize_address("b0O").unwrap_err().contains("Zeichen"));
    }

    #[test]
    fn betraege_lesen() {
        assert_eq!(parse_lbc("1").unwrap(), DEWIES);
        assert_eq!(parse_lbc("0,5").unwrap(), DEWIES / 2);
        assert_eq!(parse_lbc("0.00000001").unwrap(), 1);
        assert_eq!(parse_lbc(" 12.34 ").unwrap(), 1_234_000_000);
        for bad in ["", ".", "-1", "1.123456789", "abc", "1e3", "1.2.3", "99999999999"] {
            assert!(parse_lbc(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn adressen_zu_skripten() {
        let acct = Account::from_phrase(PHRASE).unwrap();
        let k = acct.key(0, 0).unwrap();
        let a = address_from_public(&k.public);
        assert_eq!(script_for_address(&a).unwrap(), script_for_public(&k.public));
        assert!(script_for_address("b123").is_err());
        let mut bad = a.clone();
        let last = bad.pop().unwrap();
        bad.push(if last == 'x' { 'y' } else { 'x' });
        assert!(script_for_address(&bad).is_err());
    }

    pub fn demo_draft(rate: u64) -> (Account, Draft) {
        let acct = Account::from_phrase(PHRASE).unwrap();
        let k0 = acct.key(0, 0).unwrap();
        let k1 = acct.key(0, 1).unwrap();
        let mk = |txid: &str, v: u64, k: &crate::lbrykeys::Node, idx: u32| Coin {
            txid: txid.to_string(),
            vout: 0,
            value: v,
            script: script_for_public(&k.public),
            chain: 0,
            index: idx,
        };
        let coins = vec![
            mk("11".repeat(32).as_str(), 3 * DEWIES, &k0, 0),
            mk("22".repeat(32).as_str(), DEWIES / 2, &k1, 1),
        ];
        let to = script_for_address(&acct.address(0, 5).unwrap()).unwrap();
        let change = script_for_public(&acct.key(1, 0).unwrap().public);
        let d = plan(&coins, to, Some(DEWIES), rate, change).unwrap();
        (acct, d)
    }

    #[test]
    fn planen_und_summen() {
        let (_a, d) = demo_draft(50);
        assert_eq!(d.coins.len(), 1); // 3 LBC reichen
        assert_eq!(d.fee, estimate_size(1, 2) * 50);
        assert_eq!(d.amount + d.change + d.fee, 3 * DEWIES);
        d.check().unwrap();
        // alles senden
        let acct = Account::from_phrase(PHRASE).unwrap();
        let k0 = acct.key(0, 0).unwrap();
        let c = Coin { txid: "33".repeat(32), vout: 1, value: 1_000_000, script: script_for_public(&k0.public), chain: 0, index: 0 };
        let all = plan(&[c.clone()], vec![0x51], None, 50, vec![]).unwrap();
        assert_eq!(all.amount + all.fee, 1_000_000);
        assert_eq!(all.change, 0);
        // zu wenig / Staub / Gebührenlimit
        assert!(plan(&[c.clone()], vec![0x51], Some(2_000_000), 50, vec![]).is_err());
        assert!(plan(&[c.clone()], vec![0x51], Some(100), 50, vec![]).is_err());
        assert!(plan(&[c.clone()], vec![0x51], None, 5000, vec![]).is_err());
    }

    #[test]
    fn signieren_prueft_und_liest_zurueck() {
        let (acct, d) = demo_draft(50);
        let keyfn = |chain: u32, index: u32| {
            let k = acct.key(chain, index)?;
            Ok((k.private.unwrap(), k.public))
        };
        let raw = d.sign(&keyfn).unwrap();
        let t = Tx::parse(&raw).unwrap();
        assert_eq!(t.inputs.len(), 1);
        assert_eq!(t.outputs.len(), 2);
        assert_eq!(t.outputs[0].value, DEWIES);
        // Signatur im Skript prüfen
        let ss = &t.inputs[0].script_sig;
        let sl = ss[0] as usize;
        let sig = &ss[1..1 + sl - 1];
        assert_eq!(ss[sl], 1); // SIGHASH_ALL
        let pk: [u8; 33] = ss[sl + 2..].try_into().unwrap();
        let mut unsigned = t.clone();
        for i in unsigned.inputs.iter_mut() {
            i.script_sig.clear();
        }
        let h = unsigned.sighash_all(0, &d.coins[0].script);
        assert!(ecdsa_verify(&pk, &h, sig));
        // falscher Schlüssel wird abgelehnt
        let bad = |_c: u32, _i: u32| {
            let k = acct.key(0, 9)?;
            Ok((k.private.unwrap(), k.public))
        };
        assert!(d.sign(&bad).is_err());
        // Vortransaktion prüfen
        let prev = Tx { version: 1, inputs: t.inputs.clone(), outputs: vec![TxOut { value: 777, script: vec![0x51] }], locktime: 0 };
        let prev_raw = prev.serialize();
        let id = txid_of(&prev_raw);
        assert_eq!(coin_from_prev(&prev_raw, &id, 0).unwrap(), (777, vec![0x51]));
        assert!(coin_from_prev(&prev_raw, &"00".repeat(32), 0).is_err());
        let _ = public_from_private;
    }

    #[test]
    fn dump_fuer_python() {
        if let Ok(path) = std::env::var("TX_DUMP") {
            let (acct, d) = demo_draft(50);
            let keyfn = |c: u32, i: u32| { let k = acct.key(c, i)?; Ok((k.private.unwrap(), k.public)) };
            let raw = d.sign(&keyfn).unwrap();
            std::fs::write(path, format!("{}\n{}\n", to_hex(&raw), to_hex(&d.coins[0].script))).unwrap();
        }
    }

    #[test]
    fn fremde_adressen_aus_datei() {
        if let Ok(path) = std::env::var("ADDR_FILE") {
            let text = std::fs::read_to_string(path).unwrap();
            let mut n = 0;
            for l in text.lines() {
                let (a, h) = l.split_once(' ').unwrap();
                let s = script_for_address(a).unwrap_or_else(|e| panic!("{a}: {e}"));
                assert!(to_hex(&s).contains(&h[2..]), "{a}");
                n += 1;
            }
            assert!(n >= 3000);
        }
    }
}
