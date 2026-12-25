//! Minimales Bencode für das LBRY-DHT.
//!
//! Besonderheit laut lbry.tech-Spezifikation: Die Root-Keys eines Datagramms
//! sind "0".."4". Alte Software sendet sie als Integer (`i0e`), die Spezifikation
//! nennt das "falsch", aber lbrynet sendet/akzeptiert beides. Der Decoder
//! normalisiert deshalb Integer-Keys zu ihrer dezimalen Byte-String-Form.

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Int(i64),
    Bytes(Vec<u8>),
    List(Vec<Value>),
    Dict(BTreeMap<Vec<u8>, Value>),
}

impl Value {
    pub fn bytes(b: impl AsRef<[u8]>) -> Value {
        Value::Bytes(b.as_ref().to_vec())
    }

    pub fn dict<const N: usize>(items: [(&str, Value); N]) -> Value {
        Value::Dict(items.into_iter().map(|(k, v)| (k.as_bytes().to_vec(), v)).collect())
    }

    pub fn as_int(&self) -> Option<i64> {
        if let Value::Int(i) = self { Some(*i) } else { None }
    }

    pub fn as_bytes(&self) -> Option<&[u8]> {
        if let Value::Bytes(b) = self { Some(b) } else { None }
    }

    pub fn as_list(&self) -> Option<&[Value]> {
        if let Value::List(l) = self { Some(l) } else { None }
    }

    pub fn as_dict(&self) -> Option<&BTreeMap<Vec<u8>, Value>> {
        if let Value::Dict(d) = self { Some(d) } else { None }
    }

    pub fn get(&self, key: &str) -> Option<&Value> {
        self.as_dict()?.get(key.as_bytes())
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum DecodeError {
    Eof,
    Invalid(&'static str),
    Trailing,
    TooDeep,
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DecodeError::Eof => write!(f, "unerwartetes Ende der Daten"),
            DecodeError::Invalid(w) => write!(f, "ungültiges Bencode: {w}"),
            DecodeError::Trailing => write!(f, "überzählige Bytes nach dem Wurzelelement"),
            DecodeError::TooDeep => write!(f, "Verschachtelung zu tief"),
        }
    }
}

impl std::error::Error for DecodeError {}

const MAX_DEPTH: usize = 16;

/// Encode mit Byte-String-Keys (spezifikationskonform).
pub fn encode(v: &Value) -> Vec<u8> {
    let mut out = Vec::new();
    enc(v, &mut out, false);
    out
}

/// Encode, wobei die Keys des Wurzel-Dictionarys, die rein numerisch sind,
/// als Integer geschrieben werden (`i0e`). Verschachtelte Dictionaries
/// behalten Byte-String-Keys.
pub fn encode_numeric_root_keys(v: &Value) -> Vec<u8> {
    let mut out = Vec::new();
    enc(v, &mut out, true);
    out
}

fn numeric_key(k: &[u8]) -> Option<i64> {
    if k.is_empty() || k.len() > 18 || !k.iter().all(u8::is_ascii_digit) {
        return None;
    }
    std::str::from_utf8(k).ok()?.parse().ok()
}

fn push_bytes(out: &mut Vec<u8>, b: &[u8]) {
    out.extend_from_slice(b.len().to_string().as_bytes());
    out.push(b':');
    out.extend_from_slice(b);
}

fn enc(v: &Value, out: &mut Vec<u8>, root_int_keys: bool) {
    match v {
        Value::Int(i) => {
            out.push(b'i');
            out.extend_from_slice(i.to_string().as_bytes());
            out.push(b'e');
        }
        Value::Bytes(b) => push_bytes(out, b),
        Value::List(l) => {
            out.push(b'l');
            for x in l {
                enc(x, out, false);
            }
            out.push(b'e');
        }
        Value::Dict(d) => {
            out.push(b'd');
            for (k, x) in d {
                match (root_int_keys, numeric_key(k)) {
                    (true, Some(n)) => {
                        out.push(b'i');
                        out.extend_from_slice(n.to_string().as_bytes());
                        out.push(b'e');
                    }
                    _ => push_bytes(out, k),
                }
                enc(x, out, false);
            }
            out.push(b'e');
        }
    }
}

pub fn decode(data: &[u8]) -> Result<Value, DecodeError> {
    let mut p = 0;
    let v = dec(data, &mut p, 0)?;
    if p != data.len() {
        return Err(DecodeError::Trailing);
    }
    Ok(v)
}

fn dec(d: &[u8], p: &mut usize, depth: usize) -> Result<Value, DecodeError> {
    if depth > MAX_DEPTH {
        return Err(DecodeError::TooDeep);
    }
    let c = *d.get(*p).ok_or(DecodeError::Eof)?;
    match c {
        b'i' => {
            *p += 1;
            let start = *p;
            while *d.get(*p).ok_or(DecodeError::Eof)? != b'e' {
                *p += 1;
            }
            let s = std::str::from_utf8(&d[start..*p]).map_err(|_| DecodeError::Invalid("int"))?;
            let n: i64 = s.parse().map_err(|_| DecodeError::Invalid("int"))?;
            *p += 1;
            Ok(Value::Int(n))
        }
        b'l' => {
            *p += 1;
            let mut v = Vec::new();
            while *d.get(*p).ok_or(DecodeError::Eof)? != b'e' {
                v.push(dec(d, p, depth + 1)?);
            }
            *p += 1;
            Ok(Value::List(v))
        }
        b'd' => {
            *p += 1;
            let mut m = BTreeMap::new();
            while *d.get(*p).ok_or(DecodeError::Eof)? != b'e' {
                let k = match dec(d, p, depth + 1)? {
                    Value::Int(n) => n.to_string().into_bytes(),
                    Value::Bytes(b) => b,
                    _ => return Err(DecodeError::Invalid("dict-key")),
                };
                let v = dec(d, p, depth + 1)?;
                m.insert(k, v);
            }
            *p += 1;
            Ok(Value::Dict(m))
        }
        b'0'..=b'9' => {
            let start = *p;
            while *d.get(*p).ok_or(DecodeError::Eof)? != b':' {
                if !d[*p].is_ascii_digit() {
                    return Err(DecodeError::Invalid("laenge"));
                }
                *p += 1;
            }
            let len: usize = std::str::from_utf8(&d[start..*p])
                .ok()
                .and_then(|s| s.parse().ok())
                .ok_or(DecodeError::Invalid("laenge"))?;
            *p += 1;
            let end = p.checked_add(len).ok_or(DecodeError::Invalid("laenge"))?;
            if end > d.len() {
                return Err(DecodeError::Eof);
            }
            let b = d[*p..end].to_vec();
            *p = end;
            Ok(Value::Bytes(b))
        }
        _ => Err(DecodeError::Invalid("typ")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_vektoren() {
        assert_eq!(encode(&Value::Int(42)), b"i42e");
        assert_eq!(encode(&Value::Int(-3)), b"i-3e");
        assert_eq!(encode(&Value::bytes("spam")), b"4:spam");
        assert_eq!(
            encode(&Value::List(vec![Value::bytes("spam"), Value::Int(42)])),
            b"l4:spami42ee"
        );
        assert_eq!(
            encode(&Value::dict([("cow", Value::bytes("moo")), ("spam", Value::bytes("eggs"))])),
            b"d3:cow3:moo4:spam4:eggse"
        );
    }

    #[test]
    fn roundtrip() {
        let v = Value::dict([
            ("a", Value::List(vec![Value::Int(1), Value::bytes(vec![0u8, 255, 7])])),
            ("b", Value::dict([("x", Value::Int(0))])),
        ]);
        assert_eq!(decode(&encode(&v)).unwrap(), v);
    }

    #[test]
    fn integer_keys_werden_normalisiert() {
        let a = decode(b"di0ei0ei1ei5ee").unwrap();
        let b = decode(b"d1:0i0e1:1i5ee").unwrap();
        assert_eq!(a, b);
        assert_eq!(a.get("1").and_then(Value::as_int), Some(5));
    }

    #[test]
    fn numerische_root_keys_als_integer() {
        let v = Value::dict([("0", Value::Int(0)), ("3", Value::bytes("ping"))]);
        assert_eq!(encode_numeric_root_keys(&v), b"di0ei0ei3e4:pinge");
        // Verschachtelte Dicts behalten Byte-String-Keys
        let n = Value::dict([("0", Value::dict([("1", Value::Int(1))]))]);
        assert_eq!(encode_numeric_root_keys(&n), b"di0ed1:1i1eee");
    }

    #[test]
    fn fehlerfaelle() {
        assert_eq!(decode(b"i42"), Err(DecodeError::Eof));
        assert_eq!(decode(b"5:abc"), Err(DecodeError::Eof));
        assert_eq!(decode(b"i1eX"), Err(DecodeError::Trailing));
        assert!(decode(b"x").is_err());
        assert!(decode(b"99999999999999999999:a").is_err());
        let tief = vec![b'l'; 100];
        assert_eq!(decode(&tief), Err(DecodeError::TooDeep));
    }
}
