//! Sammel-Ankündigung für sehr viele Hashes.
//!
//! Der gewöhnliche Weg sucht für jeden Hash neu die 8 nächsten Nodes und trägt ihn dort ein. Das sind rund 20 Anfragen
//! je Hash, fast alle an dieselben Nodes. Hier merkt sich der Node einmal alle erreichbaren Nodes des Netzes samt ihrem
//! Token (ein Token gilt für alle Hashes, nicht nur für einen), rechnet die 8 nächsten selbst aus und schickt nur noch die
//! Einträge. Für die anderen Nodes sieht jeder Eintrag aus wie bisher, am Protokoll ändert sich nichts.

use super::direct::{Many, DEAD_FOR, FIRST_WAIT, MAX_NODES};
use super::*;

/// Abstand zwischen zwei Anfragen an denselben Node: höchstens 8 in der Sekunde.
const GAP: Duration = Duration::from_millis(125);
/// So viele unbeantwortete Anfragen je Node gleichzeitig.
const IN_FLIGHT: usize = 4;
/// Das Original-SDK wechselt den Token alle 5 Minuten und nimmt den vorigen noch an. Vorher erneuern.
const TOKEN_AGE: Duration = Duration::from_secs(240);
/// So viele Hashes sind gleichzeitig in Arbeit.
const WINDOW: usize = 1000;
/// Reicht einer der 8 nicht, folgen die nächsten.
const RESERVE: usize = 4;
/// So oft in Folge ohne Antwort: Node gilt als weg.
const DEAD: u8 = 5;
/// So viele Anfragen der Rundfrage sind gleichzeitig offen. In den Listen stehen viele tote Adressen, jede kostet nur Warten.
const OPEN: usize = 256;

struct BNode {
    c: Contact,
    token: Option<(Vec<u8>, Instant)>,
    fails: u8,
}

/// Alle Nodes, die bei der letzten Rundfrage geantwortet haben.
pub struct NetMap {
    nodes: Vec<BNode>,
    dead: HashMap<SocketAddrV4, Instant>,
    pub built: Instant,
}

impl NetMap {
    /// So viele Adressen haben nicht geantwortet.
    pub fn dead(&self) -> usize {
        self.dead.len()
    }

    pub fn len(&self) -> usize {
        self.nodes.iter().filter(|n| n.fails < DEAD).count()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Die `n` nächsten Nodes zu `key`, nächster zuerst.
    fn closest(&self, key: &NodeId, n: usize) -> Vec<u32> {
        let mut v: Vec<(NodeId, u32)> =
            self.nodes.iter().enumerate().filter(|(_, b)| b.fails < DEAD).map(|(i, b)| (crate::id::xor(key, &b.c.id), i as u32)).collect();
        if v.len() > n {
            v.select_nth_unstable(n);
            v.truncate(n);
        }
        v.sort_unstable();
        v.into_iter().map(|x| x.1).collect()
    }
}

/// Ergebnis für einen Hash.
#[derive(Debug, Clone, Copy)]
pub struct Bulked {
    pub key: NodeId,
    /// So viele Nodes haben den Eintrag bestätigt.
    pub stored: usize,
}

struct Job {
    key: NodeId,
    cand: Vec<u32>,
    next: usize,
    open: usize,
    ok: usize,
}

#[derive(Default)]
struct Lane {
    q: VecDeque<(usize, u8)>, // Auftrag, Versuch
    fly: usize,
    at: Option<Instant>,
    token_fly: bool,
}

struct Fly {
    node: u32,
    job: Option<(usize, u8)>, // None = Token holen
    sent: Instant,
}

impl Node {
    /// Fragt sich durch das ganze Netz. `None`, wenn zu wenige oder zu viele Nodes gefunden wurden (mehr als `MAX_NODES`).
    /// Adressen, die zweimal nicht geantwortet haben, werden zwei Stunden lang übersprungen. Das Ergebnis ist zugleich die
    /// neue Liste für die direkte Suche. Gefragt wird von der fremden Adresse aus: Auf die Karte gehört nur, wer jedem
    /// antwortet. Die Token gelten für unsere IP, nicht für einen Port.
    pub fn net_map(&self, prev: Option<&NetMap>) -> Option<NetMap> {
        /// Eine Adresse, drei Fragen: Token und Nachbarn zu einem zufälligen Schlüssel, dann ihre eigenen Nachbarn und die am
        /// anderen Ende. Damit nennt sie fast alle, die sie kennt, und es tauchen auch Nodes auf, die kaum jemand kennt.
        struct Visit {
            addr: SocketAddrV4,
            id: NodeId,
            step: u8,
            again: bool,
        }
        fn question(v: &Visit) -> Method {
            match v.step {
                0 => Method::FindValue { key: crate::id::random_id(), page: None },
                1 => Method::FindNode { key: v.id },
                _ => Method::FindNode { key: v.id.map(|b| !b) },
            }
        }
        let inner = &self.inner;
        let own = inner.cfg.node_id;
        // Ein einziger lebender Kontakt genügt: Jeder nennt seine Nachbarn
        let mut start: Vec<Contact> = inner.routing.lock().unwrap().all();
        start.extend(self.directory());
        start.extend(prev.iter().flat_map(|m| m.nodes.iter().map(|b| b.c)));
        let mut dead: HashMap<SocketAddrV4, Instant> = inner.dir.lock().unwrap().dead.clone();
        dead.extend(prev.iter().flat_map(|m| m.dead.iter().map(|(a, t)| (*a, *t))));
        dead.retain(|_, t| t.elapsed() < DEAD_FOR);
        let mut seen: HashSet<SocketAddrV4> = HashSet::new();
        let mut front: VecDeque<SocketAddrV4> = start.iter().filter(|c| c.id != own && seen.insert(c.addr)).map(|c| c.addr).collect();
        let mut visits: Vec<Visit> = Vec::new();
        let mut nodes: HashMap<NodeId, BNode> = HashMap::new();
        let scout = inner.scout();
        let mut many = Many::new(scout);
        let mut silent: Vec<SocketAddrV4> = Vec::new();
        let mut sweep = Instant::now();
        while inner.running.load(Ordering::Relaxed) {
            while many.open() < OPEN {
                let Some(addr) = front.pop_front() else { break };
                if !dead.contains_key(&addr) {
                    let v = Visit { addr, id: own, step: 0, again: false };
                    many.send(visits.len(), addr, question(&v));
                    visits.push(v);
                }
            }
            if many.open() == 0 {
                break;
            }
            if let Some((i, Ok(r))) = many.next(Duration::from_millis(50)) {
                // Die Id steht in der Antwort: die gemeldete kann veraltet sein
                let (id, v) = (r.node_id, &mut visits[i]);
                inner.admit(id, v.addr);
                if inner.stranger.is_some() {
                    scout.admit(id, v.addr); // für die Gegenprobe
                }
                let more: Vec<ContactInfo> = if v.step > 0 {
                    r.contacts().unwrap_or_default()
                } else {
                    let Some(f) = r.find_value() else { continue };
                    if let (Some(t), true) = (f.token, id != own) {
                        nodes.insert(id, BNode { c: Contact { id, addr: v.addr }, token: Some((t, Instant::now())), fails: 0 });
                    }
                    f.contacts
                };
                (v.id, v.again) = (id, false);
                if v.step < 2 {
                    v.step += 1;
                    many.send(i, v.addr, question(v));
                }
                front.extend(
                    more.into_iter().filter(|c| c.id != own && c.addr.port() != 0 && !c.addr.ip().is_unspecified() && seen.insert(c.addr)).map(|c| c.addr),
                );
            }
            if sweep.elapsed() > Duration::from_millis(200) {
                sweep = Instant::now();
                for i in many.late(|i| if visits[i].again { scout.slow_timeout() } else { FIRST_WAIT }) {
                    let v = &mut visits[i];
                    if v.again && v.step == 0 {
                        dead.insert(v.addr, Instant::now());
                        silent.push(v.addr);
                    } else if !v.again {
                        v.again = true;
                        many.send(i, v.addr, question(v));
                    }
                }
            }
            if nodes.len() > MAX_NODES || seen.len() > MAX_NODES * 4 {
                return None;
            }
        }
        drop(many);
        if nodes.len() < inner.cfg.bucket_size {
            return None;
        }
        // Erst jetzt streichen: Ohne Netz schweigen alle
        silent.into_iter().for_each(|a| inner.unreachable(a));
        self.set_directory(nodes.values().map(|b| b.c).collect(), Duration::ZERO);
        inner.dir.lock().unwrap().dead = dead.clone();
        Some(NetMap { nodes: nodes.into_values().collect(), dead, built: Instant::now() })
    }

    /// Karte aus der Liste, die für die direkte Suche ohnehin da ist, ohne Rundfrage. `None`, solange sie dafür nicht reicht.
    /// Wer inzwischen weg ist, fällt beim Eintragen auf, dann rückt der nächste nach.
    pub fn net_map_listed(&self) -> Option<NetMap> {
        if !self.listed() {
            return None;
        }
        let nodes = self.directory().into_iter().map(|c| BNode { c, token: None, fails: 0 }).collect();
        Some(NetMap { nodes, dead: HashMap::new(), built: Instant::now() })
    }

    /// Gegenprobe: Welcher Anteil der auf gewöhnlichem Weg gefundenen nächsten Nodes steht auch in unserer Rechnung vorn?
    pub fn net_map_check(&self, map: &NetMap, key: NodeId) -> Option<f64> {
        let k = self.inner.cfg.bucket_size;
        let l = self.inner.scout().iterative_find_thorough(key, false).closest;
        if l.is_empty() {
            return None;
        }
        let mine: HashSet<NodeId> = map.closest(&key, k).into_iter().map(|i| map.nodes[i as usize].c.id).collect();
        Some(l.iter().filter(|c| mine.contains(&c.id)).count() as f64 / l.len() as f64)
    }

    /// Trägt `keys` der Reihe nach ein. Nach `round` kommen keine neuen dazu, angefangene werden beendet
    /// (höchstens noch 40 s). Zurück kommen nur die bearbeiteten.
    pub fn announce_bulk(&self, map: &mut NetMap, keys: &[NodeId], round: Duration) -> Vec<Bulked> {
        self.announce_bulk_as(map, keys, round, self.inner.cfg.node_id, self.inner.cfg.peer_port)
    }

    /// Wie `announce_bulk`, aber unter einer anderen Kennung und mit einem anderen Port im Eintrag. Die Kennung geht unverändert
    /// an jeden, der den Schlüssel sucht, sie kann deshalb auch etwas anderes tragen als eine Node-ID. Braucht eigene Adressen
    /// (`extra_sockets`): Über den eigenen Port ginge der Eintrag unter unserer Node-ID hinaus.
    pub fn announce_bulk_as(&self, map: &mut NetMap, keys: &[NodeId], round: Duration, id: NodeId, port: u16) -> Vec<Bulked> {
        let inner = &self.inner;
        if id != inner.cfg.node_id && !inner.cfg.extra_sockets {
            return Vec::new();
        }
        let (k, wait) = (inner.cfg.bucket_size, inner.slow_timeout());
        let (tx, rx) = mpsc::channel::<Message>();
        let mut lanes: Vec<Lane> = (0..map.nodes.len()).map(|_| Lane::default()).collect();
        let mut jobs: HashMap<usize, Job> = HashMap::new();
        let mut fly: HashMap<RpcId, Fly> = HashMap::new();
        let mut out: Vec<Bulked> = Vec::new();
        let (start, mut idx, mut sweep) = (Instant::now(), 0usize, Instant::now());
        // Eintrag bei einem Node endgültig gescheitert: den nächsten aus der Reserve nehmen oder abschließen
        fn miss(j: usize, jobs: &mut HashMap<usize, Job>, lanes: &mut [Lane], map: &NetMap, out: &mut Vec<Bulked>) {
            let Some(job) = jobs.get_mut(&j) else { return };
            while job.next < job.cand.len() {
                let n = job.cand[job.next] as usize;
                job.next += 1;
                if map.nodes[n].fails < DEAD {
                    lanes[n].q.push_back((j, 0));
                    return;
                }
            }
            job.open -= 1;
            finish(j, jobs, out);
        }
        fn finish(j: usize, jobs: &mut HashMap<usize, Job>, out: &mut Vec<Bulked>) {
            if jobs.get(&j).map(|x| x.open == 0).unwrap_or(false) {
                if let Some(x) = jobs.remove(&j) {
                    out.push(Bulked { key: x.key, stored: x.ok });
                }
            }
        }
        loop {
            let running = inner.running.load(Ordering::Relaxed);
            while running && jobs.len() < WINDOW && idx < keys.len() && start.elapsed() < round {
                let cand = map.closest(&keys[idx], k + RESERVE);
                let n = cand.len().min(k);
                if n == 0 {
                    break;
                }
                for i in &cand[..n] {
                    lanes[*i as usize].q.push_back((idx, 0));
                }
                jobs.insert(idx, Job { key: keys[idx], cand, next: n, open: n, ok: 0 });
                idx += 1;
            }
            if jobs.is_empty() || !running || start.elapsed() > round + Duration::from_secs(40) {
                break;
            }
            let now = Instant::now();
            let by = inner.sender_of(id);
            if by.is_none() && id != inner.cfg.node_id {
                break; // keine Adresse mehr frei, und unter der eigenen Kennung wäre der Eintrag falsch
            }
            for (i, l) in lanes.iter_mut().enumerate() {
                if l.q.is_empty() || l.fly >= IN_FLIGHT || l.at.map(|t| now < t).unwrap_or(false) || map.nodes[i].fails >= DEAD {
                    continue;
                }
                let b = &map.nodes[i];
                let (method, job) = match &b.token {
                    Some((t, at)) if at.elapsed() < TOKEN_AGE => {
                        let Some((j, a)) = l.q.pop_front() else { continue };
                        let Some(x) = jobs.get(&j) else { continue };
                        let m = Method::Store { key: x.key, token: t.clone(), port, publisher: id, age: 0 };
                        (m, Some((j, a)))
                    }
                    _ if l.token_fly => continue,
                    _ => {
                        l.token_fly = true;
                        (Method::FindValue { key: crate::id::random_id(), page: None }, None)
                    }
                };
                let rpc_id: RpcId = random_bytes::<RPC_ID_LEN>();
                inner.pending.lock().unwrap().insert(rpc_id, (b.c.addr, tx.clone()));
                inner.send_by(by.as_deref(), &inner.question(by.as_deref(), rpc_id, method), b.c.addr);
                l.fly += 1;
                l.at = Some(now + GAP);
                fly.insert(rpc_id, Fly { node: i as u32, job, sent: now });
            }
            // Antworten
            let mut got = rx.recv_timeout(Duration::from_millis(5)).ok();
            while let Some(m) = got {
                let (id, res) = match m {
                    Message::Response(r) => (r.rpc_id, Ok(r)),
                    Message::Error(e) => (e.rpc_id, Err(e)),
                    Message::Request(_) => break,
                };
                if let Some(f) = fly.remove(&id) {
                    let n = f.node as usize;
                    lanes[n].fly -= 1;
                    map.nodes[n].fails = 0;
                    match (f.job, res) {
                        (None, r) => {
                            lanes[n].token_fly = false;
                            match r.ok().and_then(|r| r.find_value()).and_then(|v| v.token) {
                                Some(t) => map.nodes[n].token = Some((t, Instant::now())),
                                None => map.nodes[n].fails = DEAD, // ohne Token ist dort nichts einzutragen
                            }
                        }
                        (Some((j, _)), Ok(r)) if r.is_ok() => {
                            if let Some(x) = jobs.get_mut(&j) {
                                x.ok += 1;
                                x.open -= 1;
                            }
                            finish(j, &mut jobs, &mut out);
                        }
                        (Some((j, a)), Err(_)) if a == 0 => {
                            // meist ein abgelaufener Token: neu holen und noch einmal
                            map.nodes[n].token = None;
                            lanes[n].q.push_front((j, 1));
                        }
                        (Some((j, _)), _) => miss(j, &mut jobs, &mut lanes, map, &mut out),
                    }
                }
                got = rx.try_recv().ok();
            }
            // Ausgebliebene Antworten und verschwundene Nodes
            if sweep.elapsed() > Duration::from_millis(250) {
                sweep = Instant::now();
                let late: Vec<RpcId> = fly.iter().filter(|(_, f)| f.sent.elapsed() > wait).map(|(i, _)| *i).collect();
                for id in late {
                    inner.pending.lock().unwrap().remove(&id);
                    let Some(f) = fly.remove(&id) else { continue };
                    let n = f.node as usize;
                    lanes[n].fly -= 1;
                    map.nodes[n].fails = (map.nodes[n].fails + 1).min(DEAD);
                    match f.job {
                        None => lanes[n].token_fly = false,
                        Some((j, 0)) => lanes[n].q.push_back((j, 1)), // UDP verliert Pakete: einmal wiederholen
                        Some((j, _)) => miss(j, &mut jobs, &mut lanes, map, &mut out),
                    }
                }
                for n in 0..lanes.len() {
                    if map.nodes[n].fails >= DEAD && !lanes[n].q.is_empty() {
                        for (j, _) in std::mem::take(&mut lanes[n].q) {
                            miss(j, &mut jobs, &mut lanes, map, &mut out);
                        }
                    }
                }
            }
        }
        let mut p = inner.pending.lock().unwrap();
        for id in fly.keys() {
            p.remove(id);
        }
        drop(p);
        out.extend(jobs.into_values().map(|x| Bulked { key: x.key, stored: x.ok }));
        out
    }
}
