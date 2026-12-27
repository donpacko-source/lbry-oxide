//! Direkte Suche über die Liste aller Nodes.
//!
//! Die gewöhnliche Suche fragt sich Runde für Runde an einen Schlüssel heran und wartet dabei oft auf tote Adressen.
//! Im LBRY-Netz gibt es nur einige hundert Nodes. Wer sie alle kennt, rechnet die nächsten zum Schlüssel selbst aus und
//! fragt sie gleichzeitig: Die Antwort ist nach einer einzigen Hin- und Rückreise da.
//!
//! Für die anderen Nodes ist es eine Anfrage wie jede andere, am Protokoll ändert sich nichts. Fehlt die Liste oder
//! antworten zu wenige, bleibt es bei der gewöhnlichen Suche.

use super::*;

/// So viele Nodes werden auf einmal gefragt. Eingetragen wird bei den 8 nächsten, die übrigen fangen Ausfälle auf.
const ASK: usize = 12;
/// Wer bis dahin schweigt, wird noch einmal gefragt (UDP verliert Pakete).
const AGAIN: Duration = Duration::from_millis(400);
/// Länger dauert eine Runde nicht.
const ROUND: Duration = Duration::from_millis(1500);
/// Nach dem ersten Treffer noch kurz auf weitere Anbieter warten.
const MORE: Duration = Duration::from_millis(100);
/// So viele müssen antworten, damit das Ergebnis zählt (auch „das hat niemand“).
const SURE: usize = 5;
/// Mit weniger Nodes ist die Liste kein Ersatz für die Suche.
const LEAST: usize = 16;
/// So oft in Folge keine Antwort (jeweils auf zwei Anfragen): Der Node ist weg.
const MISSES: u8 = 2;
/// Wartezeit beim ersten Versuch: kurz, denn die meisten antworten sofort oder nie.
pub(super) const FIRST_WAIT: Duration = Duration::from_millis(2500);
/// So lange wird eine Adresse, die nicht antwortet, nicht wieder gefragt.
pub(super) const DEAD_FOR: Duration = Duration::from_secs(2 * 3600);
/// So lange prüft unsere eigene Adresse, wenn die fremde nicht durchkommt.
const DEAF_FOR: Duration = Duration::from_secs(600);
/// So viele müssen uns antworten, während sie der fremden Adresse schweigen, damit es an ihr liegt und nicht an ihnen.
const DEAF: usize = 3;
/// Mehr Nodes nimmt die Liste nicht auf.
pub(super) const MAX_NODES: usize = 5_000;

/// Alle Nodes, die geantwortet haben, und die Adressen, die es zuletzt nicht taten.
#[derive(Default)]
pub(super) struct Directory {
    /// Adresse -> Id und Fehlversuche in Folge
    pub nodes: HashMap<SocketAddrV4, (NodeId, u8)>,
    pub dead: HashMap<SocketAddrV4, Instant>,
    /// Wann die Liste übernommen wurde und wie alt sie da schon war
    pub at: Option<(Instant, Duration)>,
}

impl Directory {
    /// Merkt sich eine Adresse, die nicht antwortet.
    fn bury(&mut self, addr: SocketAddrV4) {
        self.dead.retain(|_, t| t.elapsed() < DEAD_FOR);
        if self.dead.len() < 4 * MAX_NODES {
            self.dead.insert(addr, Instant::now());
        }
    }
}

/// Viele Anfragen zugleich über einen einzigen Kanal, ohne einen Thread je Anfrage.
pub(super) struct Many<'a> {
    inner: &'a Inner,
    by: Option<Arc<Sender>>,
    tx: mpsc::Sender<Message>,
    rx: mpsc::Receiver<Message>,
    open: HashMap<RpcId, (usize, Instant)>,
}

impl<'a> Many<'a> {
    pub fn new(inner: &'a Inner) -> Many<'a> {
        Many::by(inner, None)
    }

    /// Wie `new`, die Fragen gehen aber von `by` aus.
    pub fn by(inner: &'a Inner, by: Option<Arc<Sender>>) -> Many<'a> {
        let (tx, rx) = mpsc::channel();
        Many { inner, by, tx, rx, open: HashMap::new() }
    }

    /// Schickt eine Anfrage; `job` kommt mit der Antwort zurück.
    pub fn send(&mut self, job: usize, to: SocketAddrV4, method: Method) {
        let rpc_id: RpcId = random_bytes::<RPC_ID_LEN>();
        self.inner.pending.lock().unwrap().insert(rpc_id, (to, self.tx.clone()));
        self.open.insert(rpc_id, (job, Instant::now()));
        let by = self.by.as_deref();
        self.inner.send_by(by, &self.inner.question(by, rpc_id, method), to);
    }

    pub fn open(&self) -> usize {
        self.open.len()
    }

    /// Die nächste Antwort oder Fehlermeldung.
    pub fn next(&mut self, wait: Duration) -> Option<(usize, Result<Response, ErrorMsg>)> {
        let (id, r) = match self.rx.recv_timeout(wait).ok()? {
            Message::Response(r) => (r.rpc_id, Ok(r)),
            Message::Error(e) => (e.rpc_id, Err(e)),
            Message::Request(_) => return None,
        };
        self.open.remove(&id).map(|(job, _)| (job, r))
    }

    /// Nimmt alle Anfragen heraus, die schon länger als `wait(job)` ohne Antwort sind.
    pub fn late(&mut self, wait: impl Fn(usize) -> Duration) -> Vec<usize> {
        let ids: Vec<RpcId> = self.open.iter().filter(|(_, (job, at))| at.elapsed() > wait(*job)).map(|(id, _)| *id).collect();
        let mut p = self.inner.pending.lock().unwrap();
        ids.iter()
            .filter_map(|id| {
                p.remove(id);
                self.open.remove(id).map(|x| x.0)
            })
            .collect()
    }
}

impl Drop for Many<'_> {
    fn drop(&mut self) {
        let mut p = self.inner.pending.lock().unwrap();
        for id in self.open.keys() {
            p.remove(id);
        }
    }
}

impl Node {
    /// Die Liste vorgeben, etwa vom letzten Start. `age`: wie alt sie schon ist.
    pub fn set_directory(&self, nodes: Vec<Contact>, age: Duration) {
        let own = self.inner.cfg.node_id;
        let mut d = self.inner.dir.lock().unwrap();
        d.nodes = nodes.into_iter().filter(|c| c.id != own).take(MAX_NODES).map(|c| (c.addr, (c.id, 0))).collect();
        d.at = Some((Instant::now(), age));
    }

    /// Alle Nodes der Liste.
    pub fn directory(&self) -> Vec<Contact> {
        self.inner.dir.lock().unwrap().nodes.iter().map(|(a, (id, _))| Contact { id: *id, addr: *a }).collect()
    }

    /// Fragt alle zugleich nach ihrem Token für unsere IP. Zurück: wer geantwortet hat, und womit.
    pub fn tokens(&self, of: &[SocketAddrV4]) -> Vec<(SocketAddrV4, Vec<u8>)> {
        let (mut many, key, start) = (Many::new(self.inner.scout()), crate::id::random_id(), Instant::now());
        for (i, a) in of.iter().enumerate() {
            many.send(i, *a, Method::FindValue { key, page: None });
        }
        let mut out = Vec::new();
        while many.open() > 0 && start.elapsed() < FIRST_WAIT {
            if let Some((i, Ok(r))) = many.next(Duration::from_millis(50)) {
                out.extend(r.find_value().and_then(|v| v.token).map(|t| (of[i], t)));
            }
        }
        out
    }

    pub fn directory_len(&self) -> usize {
        self.inner.dir.lock().unwrap().nodes.len()
    }

    /// Reicht die Liste für die direkte Suche?
    pub fn listed(&self) -> bool {
        self.directory_len() >= LEAST
    }

    /// Alter der Liste, `None` ohne Liste.
    pub fn directory_age(&self) -> Option<Duration> {
        self.inner.dir.lock().unwrap().at.map(|(t, a)| t.elapsed() + a)
    }

    /// Anbieter zu `key`, so schnell es geht: fertig kurz nach dem ersten Treffer.
    pub fn find_first(&self, key: NodeId) -> Vec<CompactPeer> {
        let direct = self.inner.find_direct(key, true);
        match direct {
            Some(l) if !l.peers.is_empty() => return l.peers,
            _ => {}
        }
        // Zur Sicherheit noch auf dem gewöhnlichen Weg, der ebenfalls mit dem ersten Treffer endet
        let l = self.inner.iterative_find_mode(key, true, true, true);
        if !l.peers.is_empty() || direct.is_some() {
            return l.peers;
        }
        self.inner.iterative_find_mode(key, true, false, true).peers
    }

    /// Alle Anbieter zu `key`.
    pub fn find_all(&self, key: NodeId) -> Vec<CompactPeer> {
        self.find_sure(key).unwrap_or_default()
    }

    /// Wie `find_all`, aber `None`, wenn zu wenige geantwortet haben, um „das hat niemand“ zu sagen.
    pub fn find_sure(&self, key: NodeId) -> Option<Vec<CompactPeer>> {
        let l = self.inner.find_direct(key, false).unwrap_or_else(|| self.inner.iterative_find(key, true));
        (!l.peers.is_empty() || l.closest.len() >= SURE).then_some(l.peers)
    }

    /// Wie `find_all`, aber `None`, wenn es ohne brauchbare Liste nicht geht.
    pub fn find_listed(&self, key: NodeId) -> Option<Vec<CompactPeer>> {
        self.inner.find_direct(key, false).map(|l| l.peers)
    }
}

impl Inner {
    /// Wer für uns nachsieht, ob ein Node jedem antwortet: die fremde Adresse, sonst wir selbst.
    pub(super) fn scout(&self) -> &Inner {
        self.stranger.as_ref().filter(|_| !self.deaf.lock().unwrap().is_some_and(|t| t.elapsed() < DEAF_FOR)).map_or(self, |s| &s.inner)
    }

    /// Pingt alle zugleich (mit `scout`). Wer antwortet, kommt in Liste und Tabelle, wer zweimal schweigt, heraus.
    /// `online`: Wir haben sicher Netz. Sonst gilt Schweigen nur, wenn wenigstens einer geantwortet hat.
    /// `more` liefert laufend weitere, damit ein stummer die anderen nicht aufhält. Zurück kommen die Antwortenden.
    pub(super) fn check_all(&self, addrs: &[SocketAddrV4], online: bool, more: impl Fn() -> Vec<SocketAddrV4>) -> Vec<SocketAddrV4> {
        let scout = self.scout();
        let (good, silent) = self.ping_all(scout, addrs, more, |id, a| self.admit(id, a));
        let mut sure = online || !good.is_empty();
        if good.is_empty() && !silent.is_empty() && !std::ptr::eq(scout, self) {
            // Kein einziger hat der fremden Adresse geantwortet. Kommt sie überhaupt durch? Manche Mobilfunknetze lassen nach
            // vielen Anfragen eine Weile keine neue Adresse mehr zu, manche Firewall nie
            let mut known: Vec<SocketAddrV4> = self.routing.lock().unwrap().all().into_iter().map(|c| c.addr).collect();
            known.extend(self.dir.lock().unwrap().nodes.keys());
            known.retain(|a| !silent.contains(a));
            known.truncate(5);
            sure = !self.ping_all(scout, &known, Vec::new, |_, _| {}).0.is_empty();
            if !sure {
                let back = Mutex::new(Vec::new());
                known.extend(&silent);
                let ours = self.ping_all(self, &known, Vec::new, |id, a| back.lock().unwrap().push((id, a))).0;
                if ours.len() >= DEAF {
                    *self.deaf.lock().unwrap() = Some(Instant::now());
                    back.into_inner().unwrap().into_iter().for_each(|(id, a)| self.admit(id, a));
                    return ours;
                }
            }
        }
        if sure {
            silent.into_iter().for_each(|a| self.unreachable(a));
        }
        good
    }

    /// Pingt alle zugleich von `by` aus, jeden höchstens zweimal. Zurück: wer geantwortet hat und wer nicht.
    fn ping_all(&self, by: &Inner, addrs: &[SocketAddrV4], more: impl Fn() -> Vec<SocketAddrV4>, met: impl Fn(NodeId, SocketAddrV4)) -> (Vec<SocketAddrV4>, Vec<SocketAddrV4>) {
        let mut many = Many::new(by);
        let mut addrs = addrs.to_vec();
        let mut todo: VecDeque<usize> = (0..addrs.len()).collect();
        let mut tries = vec![0u8; addrs.len()];
        let (mut good, mut silent, mut sweep) = (Vec::new(), Vec::new(), Instant::now());
        while self.running.load(Ordering::Relaxed) {
            while many.open() < 128 {
                let Some(i) = todo.pop_front() else { break };
                tries[i] += 1;
                many.send(i, addrs[i], Method::Ping);
            }
            if many.open() == 0 {
                break;
            }
            if let Some((i, Ok(r))) = many.next(Duration::from_millis(50)) {
                if r.is_pong() {
                    met(r.node_id, addrs[i]);
                    good.push(addrs[i]);
                }
            }
            if sweep.elapsed() > Duration::from_millis(200) {
                sweep = Instant::now();
                for i in many.late(|i| if tries[i] < 2 { FIRST_WAIT } else { by.slow_timeout() }) {
                    if tries[i] < 2 {
                        todo.push_back(i);
                    } else {
                        silent.push(addrs[i]);
                    }
                }
                if addrs.len() < 1000 {
                    addrs.extend(more());
                    todo.extend(tries.len()..addrs.len());
                    tries.resize(addrs.len(), 0);
                }
            }
        }
        (good, silent)
    }

    /// Antwortet nicht jedem: aus Liste und Tabelle streichen und eine Weile nicht wieder fragen.
    pub(super) fn unreachable(&self, addr: SocketAddrV4) {
        {
            let mut r = self.routing.lock().unwrap();
            let gone: Vec<NodeId> = r.all().into_iter().filter(|c| c.addr == addr).map(|c| c.id).collect();
            gone.iter().for_each(|id| r.remove(id));
        }
        let mut d = self.dir.lock().unwrap();
        d.nodes.remove(&addr);
        d.bury(addr);
    }

    /// Ein Node hat uns geantwortet: Er lebt, unter dieser Id. Kennen wir ihn noch nicht, muss er erst zeigen, dass er auch
    /// Fremden antwortet.
    pub(super) fn alive(&self, id: NodeId, addr: SocketAddrV4) {
        if self.stranger.is_some() {
            let listed = self.dir.lock().unwrap().nodes.contains_key(&addr);
            if !listed && !self.routing.lock().unwrap().knows(&id, &addr) {
                return self.note_contact(id, addr);
            }
        }
        self.admit(id, addr);
    }

    /// Nimmt einen Node in Liste und Routing-Tabelle auf oder frischt ihn dort auf.
    pub(super) fn admit(&self, id: NodeId, addr: SocketAddrV4) {
        self.strikes.lock().unwrap().remove(&id);
        self.routing.lock().unwrap().add(Contact { id, addr });
        if id == self.cfg.node_id {
            return;
        }
        let mut d = self.dir.lock().unwrap();
        d.dead.remove(&addr);
        if d.at.is_some() && (d.nodes.len() < MAX_NODES || d.nodes.contains_key(&addr)) {
            d.nodes.insert(addr, (id, 0));
        }
    }

    /// Ein Node hat auf eine ganze Runde nicht geantwortet.
    fn missed(&self, c: &Contact) {
        {
            let mut d = self.dir.lock().unwrap();
            let gone = d.nodes.get_mut(&c.addr).map_or(true, |e| {
                e.1 += 1;
                e.1 >= MISSES
            });
            if gone {
                d.nodes.remove(&c.addr);
                d.bury(c.addr);
            }
        }
        self.strike(&c.id);
    }

    /// Die `n` nächsten zu `key` aus Liste und Routing-Tabelle (dort stehen auch Nodes, die erst nach der Liste dazukamen).
    fn nearest(&self, key: &NodeId, n: usize) -> Vec<Contact> {
        let extra = self.routing.lock().unwrap().all();
        let d = self.dir.lock().unwrap();
        let mut v: Vec<Contact> = d.nodes.iter().map(|(a, (id, _))| Contact { id: *id, addr: *a }).collect();
        v.extend(extra.into_iter().filter(|c| !d.nodes.contains_key(&c.addr) && !d.dead.get(&c.addr).is_some_and(|t| t.elapsed() < DEAD_FOR)));
        drop(d);
        if v.len() > n {
            v.select_nth_unstable_by(n, |a, b| cmp_distance(key, &a.id, &b.id));
            v.truncate(n);
        }
        v.sort_unstable_by(|a, b| cmp_distance(key, &a.id, &b.id));
        v
    }

    /// Stellt allen gleichzeitig ihre Frage nach `key` (mit Seitenzahl, wenn es mehrere Seiten gibt).
    /// `first`: fertig kurz nach dem ersten Treffer.
    fn ask(&self, to: &[(Contact, Option<u32>)], key: NodeId, first: bool) -> Vec<Option<FindValue>> {
        let mut many = Many::new(self);
        let mut got: Vec<Option<FindValue>> = to.iter().map(|_| None).collect();
        let mut done = vec![false; to.len()];
        for (i, (c, page)) in to.iter().enumerate() {
            many.send(i, c.addr, Method::FindValue { key, page: *page });
        }
        let start = Instant::now();
        let (mut end, mut again, mut hit) = (start + ROUND, false, false);
        while done.contains(&false) && self.running.load(Ordering::Relaxed) {
            let now = Instant::now();
            if now >= end {
                break;
            }
            if !again && now >= start + AGAIN {
                again = true;
                for (i, (c, page)) in to.iter().enumerate().filter(|(i, _)| !done[*i]) {
                    many.send(i, c.addr, Method::FindValue { key, page: *page });
                }
            }
            let until = if again { end } else { end.min(start + AGAIN) };
            let Some((i, r)) = many.next(until.saturating_duration_since(now)) else { continue };
            if done[i] {
                continue;
            }
            done[i] = true;
            let Ok(r) = r else { continue };
            self.alive(r.node_id, to[i].0.addr);
            if let Some(v) = r.find_value() {
                if first && !hit && !v.peers.is_empty() {
                    hit = true;
                    end = end.min(Instant::now() + MORE);
                }
                got[i] = Some(v);
            }
        }
        // Nur wer die ganze Zeit hatte, gilt als stumm, und nur, wenn andere geantwortet haben (sonst fehlt uns selbst das Netz)
        if !hit && 2 * done.iter().filter(|d| **d).count() >= to.len() {
            for ((c, _), _) in to.iter().zip(&done).filter(|(_, d)| !**d) {
                self.missed(c);
            }
        }
        got
    }

    /// Trägt `key` bei allen gleichzeitig ein. Wer schweigt, bekommt den Eintrag noch einmal, sonst kostet jedes verlorene
    /// Paket die volle Wartezeit. Zurück: wie viele bestätigt haben und die erste Fehlermeldung.
    pub(super) fn store_all(&self, to: &[(SocketAddrV4, Vec<u8>)], key: NodeId, port: u16) -> (usize, String) {
        // Das Original merkt sich je Kennung nur einen Port: Ein Eintrag mit anderem Port (iroh) braucht eine eigene, sonst
        // stünde er danach in allen unseren Einträgen.
        let by = if port == self.cfg.peer_port { self.sender() } else { self.fresh(crate::id::random_id()) };
        let publisher = by.as_ref().map_or(self.cfg.node_id, |s| s.id);
        let entry = |t: &Vec<u8>| Method::Store { key, token: t.clone(), port, publisher, age: 0 };
        let mut many = Many::by(self, by);
        let mut done = vec![false; to.len()];
        let (mut ok, mut err, mut again) = (0, String::new(), 0u32);
        let start = Instant::now();
        let end = start + self.slow_timeout();
        for (i, (a, t)) in to.iter().enumerate() {
            many.send(i, *a, entry(t));
        }
        while done.contains(&false) && self.running.load(Ordering::Relaxed) {
            let now = Instant::now();
            if now >= end {
                if err.is_empty() {
                    err = format!("{:?}", RpcError::Timeout);
                }
                break;
            }
            let next = start + 2 * AGAIN * (again + 1);
            if again < 2 && now >= next {
                again += 1;
                for (i, (a, t)) in to.iter().enumerate().filter(|(i, _)| !done[*i]) {
                    many.send(i, *a, entry(t));
                }
                continue;
            }
            let until = if again < 2 { next.min(end) } else { end };
            let Some((i, r)) = many.next(until.saturating_duration_since(now)) else { continue };
            if std::mem::replace(&mut done[i], true) {
                continue;
            }
            match r {
                Ok(r) if r.is_ok() => ok += 1,
                Ok(_) if err.is_empty() => err = "store nicht mit OK beantwortet".into(),
                Err(e) if err.is_empty() => err = format!("{:?}", RpcError::Remote(e)),
                _ => {}
            }
        }
        (ok, err)
    }

    /// Eine Runde statt vieler. `None`: Liste fehlt oder ist zu alt, dann bleibt die gewöhnliche Suche.
    /// `first`: Es genügt der erste Treffer. Sonst antworten alle, auch mit weiteren Seiten.
    pub(super) fn find_direct(&self, key: NodeId, first: bool) -> Option<Lookup> {
        if self.dir.lock().unwrap().nodes.len() < LEAST {
            return None;
        }
        let k = self.cfg.bucket_size;
        let mut out = Lookup::default();
        let mut asked: HashSet<SocketAddrV4> = HashSet::new();
        let mut seen: HashSet<[u8; 54]> = HashSet::new();
        let mut hops: Vec<(NodeId, SocketAddrV4, bool)> = Vec::new();
        let mut near = self.nearest(&key, ASK);
        for _ in 0..3 {
            asked.extend(near.iter().map(|c| c.addr));
            let ask: Vec<(Contact, Option<u32>)> = near.iter().map(|c| (*c, None)).collect();
            let (mut new, mut pages): (Vec<Contact>, Vec<(Contact, Option<u32>)>) = (Vec::new(), Vec::new());
            for (c, v) in near.iter().zip(self.ask(&ask, key, first)) {
                hops.push((c.id, c.addr, v.is_some()));
                let Some(v) = v else { continue };
                out.closest.push(*c);
                if let Some(t) = v.token {
                    out.tokens.insert(c.id, (c.addr, t));
                }
                out.peers.extend(v.peers.into_iter().filter(|p| seen.insert(p.to_bytes())));
                pages.extend((1..v.pages.unwrap_or(0).clamp(0, 16) as u32).map(|p| (*c, Some(p))));
                new.extend(v.contacts.into_iter().map(|x| Contact { id: x.id, addr: x.addr }));
            }
            if first && !out.peers.is_empty() {
                break;
            }
            if !first && !pages.is_empty() {
                for v in self.ask(&pages, key, false).into_iter().flatten() {
                    out.peers.extend(v.peers.into_iter().filter(|p| seen.insert(p.to_bytes())));
                }
            }
            // Kennt jemand einen Node, der näher liegt als unser achter? Dann ist er neu im Netz: auch ihn fragen
            out.closest.sort_unstable_by(|a, b| cmp_distance(&key, &a.id, &b.id));
            let edge = out.closest.get(k - 1).map(|c| c.id);
            {
                let d = self.dir.lock().unwrap();
                new.retain(|c| {
                    c.id != self.cfg.node_id
                        && c.addr.port() != 0
                        && !c.addr.ip().is_unspecified()
                        && !d.dead.get(&c.addr).is_some_and(|t| t.elapsed() < DEAD_FOR)
                        && edge.map_or(true, |e| cmp_distance(&key, &c.id, &e).is_lt())
                        && asked.insert(c.addr)
                });
            }
            if new.is_empty() {
                break;
            }
            new.sort_unstable_by(|a, b| cmp_distance(&key, &a.id, &b.id));
            new.truncate(ASK);
            near = new;
        }
        self.trace(key, hops, true);
        if out.closest.len() < SURE && out.peers.is_empty() {
            return None;
        }
        out.closest.sort_unstable_by(|a, b| cmp_distance(&key, &a.id, &b.id));
        out.closest.truncate(k);
        Some(out)
    }
}
