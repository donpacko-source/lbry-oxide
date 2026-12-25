//! Datagramm-Format des LBRY-DHT (UDP 4444), nach der lbry.tech-Spezifikation.
//!
//! Root-Dictionary:
//!   "0" Typ (0 Request, 1 Response, 2 Error)
//!   "1" Message-ID (20 Byte)
//!   "2" Node-ID (48 Byte)
//!   "3" Request: Methode | Response: Ergebnis | Error: Fehlertyp
//!   "4" Request: Argumente (Liste) | Error: Text | Response: fehlt
//!
//! Methoden: ping, findNode, findValue, store (Protokollversion 0 und 1).

use crate::bencode::{self, Value};
use crate::id::{NodeId, HASH_LEN};
use std::collections::BTreeMap;
use std::net::{Ipv4Addr, SocketAddrV4};

pub const RPC_ID_LEN: usize = 20;
pub const MAX_DATAGRAM: usize = 1400;
pub const PROTOCOL_VERSION: i64 = 1;
pub const COMPACT_PEER_LEN: usize = 54;
pub type RpcId = [u8; RPC_ID_LEN];

const TYPE_REQUEST: i64 = 0;
const TYPE_RESPONSE: i64 = 1;
const TYPE_ERROR: i64 = 2;

/// Wie die Root-Keys "0".."4" auf dem Draht aussehen.
/// `Bytes` ist spezifikationskonform. `Int` entspricht dem, was ältere
/// Implementierungen senden. Empfangen werden immer beide Varianten.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyStyle {
    Bytes,
    Int,
}

#[derive(Debug)]
pub enum WireError {
    Bencode(bencode::DecodeError),
    Missing(&'static str),
    Invalid(&'static str),
}

impl std::fmt::Display for WireError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WireError::Bencode(e) => write!(f, "{e}"),
            WireError::Missing(k) => write!(f, "Feld fehlt: {k}"),
            WireError::Invalid(k) => write!(f, "Feld ungültig: {k}"),
        }
    }
}

impl std::error::Error for WireError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Method {
    Ping,
    FindNode { key: NodeId },
    FindValue { key: NodeId, page: Option<u32> },
    Store { key: NodeId, token: Vec<u8>, port: u16, publisher: NodeId, age: i64 },
    Unknown(Vec<u8>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub rpc_id: RpcId,
    pub node_id: NodeId,
    pub method: Method,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    pub rpc_id: RpcId,
    pub node_id: NodeId,
    pub result: Value,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorMsg {
    pub rpc_id: RpcId,
    pub node_id: NodeId,
    pub exception: Vec<u8>,
    pub message: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    Request(Request),
    Response(Response),
    Error(ErrorMsg),
}

// ---------------------------------------------------------------- Hilfstypen

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContactInfo {
    pub id: NodeId,
    pub addr: SocketAddrV4,
}

/// 54 Byte: 4 Byte IPv4, 2 Byte TCP-Port (Blob-Download), 48 Byte Node-ID.
/// Wichtig: enthält den TCP-Port, nicht den UDP-Port.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompactPeer {
    pub ip: Ipv4Addr,
    pub tcp_port: u16,
    pub node_id: NodeId,
}

impl CompactPeer {
    pub fn to_bytes(&self) -> [u8; COMPACT_PEER_LEN] {
        let mut o = [0u8; COMPACT_PEER_LEN];
        o[0..4].copy_from_slice(&self.ip.octets());
        o[4..6].copy_from_slice(&self.tcp_port.to_be_bytes());
        o[6..].copy_from_slice(&self.node_id);
        o
    }

    pub fn from_bytes(b: &[u8]) -> Option<Self> {
        if b.len() != COMPACT_PEER_LEN {
            return None;
        }
        let mut node_id = [0u8; HASH_LEN];
        node_id.copy_from_slice(&b[6..]);
        Some(CompactPeer {
            ip: Ipv4Addr::new(b[0], b[1], b[2], b[3]),
            tcp_port: u16::from_be_bytes([b[4], b[5]]),
            node_id,
        })
    }
}

/// `[node_id (48 Byte), ip (String), udp_port (Int)]`
pub fn contact_value(id: &NodeId, addr: SocketAddrV4) -> Value {
    Value::List(vec![
        Value::bytes(id),
        Value::bytes(addr.ip().to_string()),
        Value::Int(addr.port() as i64),
    ])
}

fn parse_contacts(list: &[Value]) -> Vec<ContactInfo> {
    let mut out = Vec::new();
    for item in list {
        let Some(t) = item.as_list() else { continue };
        if t.len() < 3 {
            continue;
        }
        let (Some(id), Some(ip), Some(port)) = (t[0].as_bytes(), t[1].as_bytes(), t[2].as_int()) else {
            continue;
        };
        let Ok(id) = <NodeId>::try_from(id) else { continue };
        let Some(ip) = std::str::from_utf8(ip).ok().and_then(|s| s.parse::<Ipv4Addr>().ok()) else {
            continue;
        };
        let Ok(port) = u16::try_from(port) else { continue };
        out.push(ContactInfo { id, addr: SocketAddrV4::new(ip, port) });
    }
    out
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FindValue {
    pub token: Option<Vec<u8>>,
    pub protocol_version: i64,
    pub contacts: Vec<ContactInfo>,
    pub peers: Vec<CompactPeer>,
    /// Anzahl der Seiten mit Download-Orten (Feld "p" der Antwort).
    pub pages: Option<i64>,
}

impl Response {
    pub fn is_pong(&self) -> bool {
        self.result.as_bytes() == Some(b"pong")
    }

    pub fn is_ok(&self) -> bool {
        self.result.as_bytes() == Some(b"OK")
    }

    /// Ergebnis einer `findNode`-Antwort.
    pub fn contacts(&self) -> Option<Vec<ContactInfo>> {
        Some(parse_contacts(self.result.as_list()?))
    }

    /// Ergebnis einer `findValue`-Antwort.
    pub fn find_value(&self) -> Option<FindValue> {
        let d = self.result.as_dict()?;
        let mut fv = FindValue::default();
        fv.token = d.get(b"token".as_slice()).and_then(Value::as_bytes).map(|b| b.to_vec());
        fv.protocol_version = d.get(b"protocolVersion".as_slice()).and_then(Value::as_int).unwrap_or(0);
        fv.pages = d.get(b"p".as_slice()).and_then(Value::as_int);
        if let Some(l) = d.get(b"contacts".as_slice()).and_then(Value::as_list) {
            fv.contacts = parse_contacts(l);
        }
        // Die Peer-Liste steht unter einem Key, der so lang ist wie ein Hash.
        for (k, v) in d {
            if k.len() == HASH_LEN {
                if let Some(l) = v.as_list() {
                    fv.peers.extend(l.iter().filter_map(|x| x.as_bytes().and_then(CompactPeer::from_bytes)));
                }
            }
        }
        Some(fv)
    }
}

// ------------------------------------------------------------------ Decoding

type Dict = BTreeMap<Vec<u8>, Value>;

fn field<'a>(d: &'a Dict, k: &'static str) -> Result<&'a Value, WireError> {
    d.get(k.as_bytes()).ok_or(WireError::Missing(k))
}

fn id_of(v: &Value, what: &'static str) -> Result<NodeId, WireError> {
    v.as_bytes().and_then(|b| NodeId::try_from(b).ok()).ok_or(WireError::Invalid(what))
}

fn arg<'a>(args: &'a [Value], i: usize, what: &'static str) -> Result<&'a Value, WireError> {
    args.get(i).ok_or(WireError::Missing(what))
}

fn port_of(v: &Value) -> Result<u16, WireError> {
    v.as_int().and_then(|n| u16::try_from(n).ok()).ok_or(WireError::Invalid("port"))
}

pub fn decode_message(data: &[u8]) -> Result<Message, WireError> {
    let root = bencode::decode(data).map_err(WireError::Bencode)?;
    let d = root.as_dict().ok_or(WireError::Invalid("wurzel"))?;
    let ty = field(d, "0")?.as_int().ok_or(WireError::Invalid("0"))?;
    let rpc_id = field(d, "1")?
        .as_bytes()
        .and_then(|b| RpcId::try_from(b).ok())
        .ok_or(WireError::Invalid("1"))?;
    let node_id = id_of(field(d, "2")?, "2")?;

    match ty {
        TYPE_REQUEST => {
            let name = field(d, "3")?.as_bytes().ok_or(WireError::Invalid("3"))?;
            let args: &[Value] = d.get(b"4".as_slice()).and_then(Value::as_list).unwrap_or(&[]);
            let method = match name {
                b"ping" => Method::Ping,
                b"findNode" => Method::FindNode { key: id_of(arg(args, 0, "key")?, "key")? },
                b"findValue" => {
                    let key = id_of(arg(args, 0, "key")?, "key")?;
                    let page = args
                        .get(1)
                        .and_then(|v| v.get("p"))
                        .and_then(Value::as_int)
                        .map(|n| n.clamp(0, u32::MAX as i64) as u32);
                    Method::FindValue { key, page }
                }
                b"store" => {
                    let key = id_of(arg(args, 0, "key")?, "key")?;
                    match arg(args, 1, "token")? {
                        // Protokoll v1: key, token, port, publisher, age, {protocolVersion}
                        Value::Bytes(token) => Method::Store {
                            key,
                            token: token.clone(),
                            port: port_of(arg(args, 2, "port")?)?,
                            publisher: id_of(arg(args, 3, "publisher")?, "publisher")?,
                            age: arg(args, 4, "age")?.as_int().ok_or(WireError::Invalid("age"))?,
                        },
                        // Protokoll v0: key, {token, lbryid, port}, publisher, age
                        Value::Dict(m) => Method::Store {
                            key,
                            token: m
                                .get(b"token".as_slice())
                                .and_then(Value::as_bytes)
                                .ok_or(WireError::Missing("token"))?
                                .to_vec(),
                            port: port_of(m.get(b"port".as_slice()).ok_or(WireError::Missing("port"))?)?,
                            publisher: id_of(arg(args, 2, "publisher")?, "publisher")?,
                            age: arg(args, 3, "age")?.as_int().ok_or(WireError::Invalid("age"))?,
                        },
                        _ => return Err(WireError::Invalid("store-args")),
                    }
                }
                other => Method::Unknown(other.to_vec()),
            };
            Ok(Message::Request(Request { rpc_id, node_id, method }))
        }
        TYPE_RESPONSE => Ok(Message::Response(Response { rpc_id, node_id, result: field(d, "3")?.clone() })),
        TYPE_ERROR => Ok(Message::Error(ErrorMsg {
            rpc_id,
            node_id,
            exception: field(d, "3")?.as_bytes().unwrap_or_default().to_vec(),
            message: d.get(b"4".as_slice()).and_then(Value::as_bytes).unwrap_or_default().to_vec(),
        })),
        _ => Err(WireError::Invalid("0")),
    }
}

// ------------------------------------------------------------------ Encoding

fn pv_dict(page: Option<u32>) -> Value {
    let mut m = BTreeMap::new();
    m.insert(b"protocolVersion".to_vec(), Value::Int(PROTOCOL_VERSION));
    if let Some(p) = page {
        m.insert(b"p".to_vec(), Value::Int(p as i64));
    }
    Value::Dict(m)
}

fn request_args(r: &Request, protocol_version: i64) -> Value {
    let v1 = protocol_version >= 1;
    let mut a: Vec<Value> = Vec::new();
    match &r.method {
        Method::Ping => {
            if v1 {
                a.push(pv_dict(None));
            }
        }
        Method::FindNode { key } => {
            a.push(Value::bytes(key));
            if v1 {
                a.push(pv_dict(None));
            }
        }
        Method::FindValue { key, page } => {
            a.push(Value::bytes(key));
            if v1 {
                a.push(pv_dict(*page));
            }
        }
        Method::Store { key, token, port, publisher, age } => {
            a.push(Value::bytes(key));
            if v1 {
                a.push(Value::bytes(token));
                a.push(Value::Int(*port as i64));
                a.push(Value::bytes(publisher));
                a.push(Value::Int(*age));
                a.push(pv_dict(None));
            } else {
                a.push(Value::dict([
                    ("token", Value::bytes(token)),
                    ("lbryid", Value::bytes(r.node_id)),
                    ("port", Value::Int(*port as i64)),
                ]));
                a.push(Value::bytes(publisher));
                a.push(Value::Int(*age));
            }
        }
        Method::Unknown(_) => {}
    }
    Value::List(a)
}

fn method_name(m: &Method) -> Vec<u8> {
    match m {
        Method::Ping => b"ping".to_vec(),
        Method::FindNode { .. } => b"findNode".to_vec(),
        Method::FindValue { .. } => b"findValue".to_vec(),
        Method::Store { .. } => b"store".to_vec(),
        Method::Unknown(n) => n.clone(),
    }
}

pub fn encode_message(msg: &Message, style: KeyStyle, protocol_version: i64) -> Vec<u8> {
    let mut root: Dict = BTreeMap::new();
    let mut put = |k: &str, v: Value| {
        root.insert(k.as_bytes().to_vec(), v);
    };
    match msg {
        Message::Request(r) => {
            put("0", Value::Int(TYPE_REQUEST));
            put("1", Value::bytes(r.rpc_id));
            put("2", Value::bytes(r.node_id));
            put("3", Value::Bytes(method_name(&r.method)));
            put("4", request_args(r, protocol_version));
        }
        Message::Response(r) => {
            put("0", Value::Int(TYPE_RESPONSE));
            put("1", Value::bytes(r.rpc_id));
            put("2", Value::bytes(r.node_id));
            put("3", r.result.clone());
        }
        Message::Error(e) => {
            put("0", Value::Int(TYPE_ERROR));
            put("1", Value::bytes(e.rpc_id));
            put("2", Value::bytes(e.node_id));
            put("3", Value::Bytes(e.exception.clone()));
            put("4", Value::Bytes(e.message.clone()));
        }
    }
    let v = Value::Dict(root);
    match style {
        KeyStyle::Bytes => bencode::encode(&v),
        KeyStyle::Int => bencode::encode_numeric_root_keys(&v),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RID: RpcId = [0x01; RPC_ID_LEN];
    const NID: NodeId = [0x02; HASH_LEN];
    const KEY: NodeId = [0x03; HASH_LEN];

    fn cat(parts: &[&[u8]]) -> Vec<u8> {
        parts.concat()
    }

    #[test]
    fn ping_v1_exakte_bytes_string_keys() {
        let m = Message::Request(Request { rpc_id: RID, node_id: NID, method: Method::Ping });
        let expected = cat(&[
            b"d1:0i0e1:120:", &RID, b"1:248:", &NID, b"1:34:ping1:4ld15:protocolVersioni1eeee",
        ]);
        assert_eq!(encode_message(&m, KeyStyle::Bytes, 1), expected);
    }

    #[test]
    fn ping_v1_exakte_bytes_int_keys() {
        let m = Message::Request(Request { rpc_id: RID, node_id: NID, method: Method::Ping });
        let expected = cat(&[
            b"di0ei0ei1e20:", &RID, b"i2e48:", &NID, b"i3e4:pingi4eld15:protocolVersioni1eeee",
        ]);
        assert_eq!(encode_message(&m, KeyStyle::Int, 1), expected);
    }

    #[test]
    fn ping_v0_hat_keine_argumente() {
        let m = Message::Request(Request { rpc_id: RID, node_id: NID, method: Method::Ping });
        let bytes = encode_message(&m, KeyStyle::Bytes, 0);
        assert!(bytes.ends_with(b"1:34:ping1:4lee"));
    }

    #[test]
    fn pong_antwort_exakte_bytes() {
        let m = Message::Response(Response { rpc_id: RID, node_id: NID, result: Value::bytes("pong") });
        let expected = cat(&[b"d1:0i1e1:120:", &RID, b"1:248:", &NID, b"1:34:ponge"]);
        assert_eq!(encode_message(&m, KeyStyle::Bytes, 1), expected);
    }

    #[test]
    fn alle_methoden_roundtrip_in_beiden_stilen_und_versionen() {
        let methods = vec![
            Method::Ping,
            Method::FindNode { key: KEY },
            Method::FindValue { key: KEY, page: None },
            Method::FindValue { key: KEY, page: Some(2) },
            Method::Store { key: KEY, token: vec![9; 48], port: 3333, publisher: NID, age: 7 },
        ];
        for style in [KeyStyle::Bytes, KeyStyle::Int] {
            for pv in [0, 1] {
                for method in &methods {
                    // Seitenabfrage gibt es erst ab Protokoll v1
                    if pv == 0 && matches!(method, Method::FindValue { page: Some(_), .. }) {
                        continue;
                    }
                    let m = Message::Request(Request { rpc_id: RID, node_id: NID, method: method.clone() });
                    let back = decode_message(&encode_message(&m, style, pv)).unwrap();
                    assert_eq!(back, m, "style={style:?} pv={pv} method={method:?}");
                }
            }
        }
    }

    #[test]
    fn store_v1_argumentreihenfolge() {
        let m = Message::Request(Request {
            rpc_id: RID,
            node_id: NID,
            method: Method::Store { key: KEY, token: b"tok".to_vec(), port: 3333, publisher: NID, age: 0 },
        });
        let bytes = encode_message(&m, KeyStyle::Bytes, 1);
        let v = bencode::decode(&bytes).unwrap();
        let args = v.get("4").unwrap().as_list().unwrap();
        assert_eq!(args.len(), 6);
        assert_eq!(args[0].as_bytes().unwrap(), &KEY);
        assert_eq!(args[1].as_bytes().unwrap(), b"tok");
        assert_eq!(args[2].as_int(), Some(3333));
        assert_eq!(args[3].as_bytes().unwrap(), &NID);
        assert_eq!(args[4].as_int(), Some(0));
        assert_eq!(args[5].get("protocolVersion").and_then(Value::as_int), Some(1));
    }

    #[test]
    fn unbekannte_methode_und_fehler() {
        let raw = cat(&[b"d1:0i0e1:120:", &RID, b"1:248:", &NID, b"1:35:bogus1:4lee"]);
        match decode_message(&raw).unwrap() {
            Message::Request(r) => assert_eq!(r.method, Method::Unknown(b"bogus".to_vec())),
            _ => panic!(),
        }
        let e = Message::Error(ErrorMsg {
            rpc_id: RID,
            node_id: NID,
            exception: b"ValueError".to_vec(),
            message: b"kaputt".to_vec(),
        });
        assert_eq!(decode_message(&encode_message(&e, KeyStyle::Int, 1)).unwrap(), e);
    }

    #[test]
    fn kaputte_datagramme_werden_abgelehnt() {
        assert!(decode_message(b"").is_err());
        assert!(decode_message(b"le").is_err());
        assert!(decode_message(b"d1:0i0ee").is_err());
        // Node-ID zu kurz
        let raw = cat(&[b"d1:0i0e1:120:", &RID, b"1:23:abc1:34:pinge"]);
        assert!(decode_message(&raw).is_err());
    }

    #[test]
    fn compact_peer_ist_54_byte_mit_tcp_port() {
        let p = CompactPeer { ip: Ipv4Addr::new(1, 2, 3, 4), tcp_port: 3333, node_id: NID };
        let b = p.to_bytes();
        assert_eq!(b.len(), 54);
        assert_eq!(&b[0..4], &[1, 2, 3, 4]);
        assert_eq!(&b[4..6], &3333u16.to_be_bytes());
        assert_eq!(CompactPeer::from_bytes(&b), Some(p));
        assert_eq!(CompactPeer::from_bytes(&b[..53]), None);
    }

    #[test]
    fn find_value_antwort_wird_zerlegt() {
        let peer = CompactPeer { ip: Ipv4Addr::new(5, 6, 7, 8), tcp_port: 3333, node_id: NID };
        let mut d = BTreeMap::new();
        d.insert(b"token".to_vec(), Value::bytes(vec![7u8; 48]));
        d.insert(b"protocolVersion".to_vec(), Value::Int(1));
        d.insert(b"p".to_vec(), Value::Int(1));
        d.insert(KEY.to_vec(), Value::List(vec![Value::bytes(peer.to_bytes())]));
        d.insert(
            b"contacts".to_vec(),
            Value::List(vec![contact_value(&NID, SocketAddrV4::new(Ipv4Addr::new(9, 9, 9, 9), 4444))]),
        );
        let r = Response { rpc_id: RID, node_id: NID, result: Value::Dict(d) };
        let fv = r.find_value().unwrap();
        assert_eq!(fv.token.as_deref(), Some(&[7u8; 48][..]));
        assert_eq!(fv.protocol_version, 1);
        assert_eq!(fv.pages, Some(1));
        assert_eq!(fv.peers, vec![peer]);
        assert_eq!(fv.contacts.len(), 1);
        assert_eq!(fv.contacts[0].addr.port(), 4444);
    }
}
