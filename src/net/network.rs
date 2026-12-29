use log::{debug, info, warn};
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

use crate::blobex::{self, PeerMsg};
use crate::stats::Who;

static USED_CACHE: std::sync::Mutex<Option<(std::time::Instant, usize, u64)>> = std::sync::Mutex::new(None);

const MAX_BLOB: usize = 2 * 1024 * 1024;
const MAX_JSON: usize = 64 * 1024;

/// Blob-Körper lesen mit Fortschritts-Frist statt fester Gesamtfrist: In jedem Zeitfenster `window` müssen
/// mindestens `min_bytes` ankommen, sonst Abbruch (hängender oder tröpfelnder Peer, z. B. nach WLAN-/Mobilfunk-Wechsel).
/// Ein langsamer, aber stetiger Peer wird nicht abgewürgt; `max_total` ist nur die Obergrenze.
fn read_progress<R: Read + ?Sized>(
    r: &mut R,
    buf: &mut [u8],
    window: Duration,
    min_bytes: usize,
    max_total: Duration,
) -> Result<(), String> {
    use std::io::ErrorKind;
    let start = std::time::Instant::now();
    let mut win_start = start;
    let mut win_bytes = 0usize;
    let mut got = 0usize;
    while got < buf.len() {
        if start.elapsed() > max_total {
            return Err(format!("Blob-Körper: Gesamtfrist {} s überschritten", max_total.as_secs()));
        }
        match r.read(&mut buf[got..]) {
            Ok(0) => return Err("Verbindung beendet mitten im Blob".to_string()),
            Ok(n) => {
                got += n;
                win_bytes += n;
                // Langsame Leitung: kurz sammeln, statt für jedes Netzpaket aufzuwachen (der Kern puffert weiter).
                if n < 32 * 1024 && got < buf.len() {
                    std::thread::sleep(Duration::from_millis(4));
                }
            }
            Err(e) if matches!(e.kind(), ErrorKind::Interrupted | ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
            Err(e) => return Err(e.to_string()),
        }
        if got < buf.len() && win_start.elapsed() >= window {
            if win_bytes < min_bytes {
                return Err(format!(
                    "Blob-Körper: nur {} Byte in {} s, Peer zu langsam oder hängt",
                    win_bytes,
                    window.as_secs()
                ));
            }
            win_start = std::time::Instant::now();
            win_bytes = 0;
        }
    }
    Ok(())
}

/// Meldet dem Startschuss, wie weit das erste Stück ist.
struct Counted<'a> {
    from: &'a mut dyn Read,
    gate: &'a Gate,
    len: u64,
    got: u64,
    asked: std::time::Instant,
    first: Option<std::time::Instant>,
}

impl Read for Counted<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.from.read(buf)?;
        self.got += n as u64;
        self.gate.got.store(self.got, std::sync::atomic::Ordering::Relaxed);
        // Der Rest ist da, bevor eine andere Verbindung ihr erstes Byte bekäme: Sie darf schon bestellen.
        let first = *self.first.get_or_insert_with(std::time::Instant::now);
        let (run, answer) = (first.elapsed().as_secs_f64(), (first - self.asked).as_secs_f64());
        if self.got * 2 >= self.len && self.len.saturating_sub(self.got) as f64 * run <= self.got as f64 * answer {
            self.gate.open();
        }
        Ok(n)
    }
}

/// Startschuss für die übrigen Verbindungen: Das erste Stück läuft allein, sonst teilen sich alle die Leitung und das Abspielen
/// beginnt später. Dauert es länger als eine Sekunde, darf eine zweite Verbindung los. Wird die erste dadurch nicht langsamer, bremst
/// nicht die Leitung, sondern jede Verbindung für sich, und alle dürfen los. Hängt das Stück, holt es ein anderer Peer zusätzlich.
#[derive(Default)]
struct Gate {
    state: std::sync::Mutex<GateState>,
    moved: std::sync::Condvar,
    /// So viele Bytes des ersten Stücks sind da.
    got: std::sync::atomic::AtomicU64,
}

#[derive(Default)]
struct GateState {
    open: bool,
    /// wer das erste Stück holt
    lead: Option<String>,
    /// das erste Stück, solange es ein anderer zusätzlich holen darf
    first: Option<String>,
    since: Option<std::time::Instant>,
    waiting: usize,
    /// so viele der Wartenden dürfen schon vorher los, seit wann, und wie schnell das erste Stück bis dahin lief (Bytes je Sekunde)
    second: Option<(std::time::Instant, f64)>,
    /// Stand des ersten Stücks alle 50 ms, höchstens eine halbe Sekunde zurück
    seen: std::collections::VecDeque<(std::time::Instant, u64)>,
}

impl Gate {
    fn lock(&self) -> std::sync::MutexGuard<'_, GateState> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Wer zuerst verbunden ist, holt das erste Stück.
    fn lead(&self, peer: &str) -> bool {
        let mut g = self.lock();
        g.lead.is_none() && g.lead.replace(peer.to_string()).is_none()
    }

    fn begin(&self, hash: &str) {
        let mut g = self.lock();
        g.first = Some(hash.to_string());
        g.since = Some(std::time::Instant::now());
    }

    /// Das erste Stück ist (fast) da oder gescheitert: Alle dürfen los.
    fn open(&self) {
        let mut g = self.lock();
        g.first = None;
        if !std::mem::replace(&mut g.open, true) {
            self.moved.notify_all();
        }
    }

    fn judge(&self, g: &mut GateState, waited: Duration) {
        let got = self.got.load(std::sync::atomic::Ordering::Relaxed);
        let t = g.since.map(|t| t.elapsed()).unwrap_or(waited);
        if got == 0 {
            g.open = t >= Duration::from_millis(1500); // keine Antwort
            return;
        }
        let now = std::time::Instant::now();
        if g.seen.back().map(|x| (now - x.0).as_millis() >= 50).unwrap_or(true) {
            g.seen.push_back((now, got));
        }
        while g.seen.len() > 2 && (now - g.seen[1].0).as_millis() >= 500 {
            g.seen.pop_front();
        }
        let (t0, g0) = g.seen[0];
        let span = (now - t0).as_secs_f64();
        if span < 0.3 {
            return;
        }
        let rate = (got - g0) as f64 / span;
        let rest = (MAX_BLOB as u64).saturating_sub(got) as f64 / rate.max(1.0);
        match g.second {
            None if t >= Duration::from_secs(1) && rest > 1.0 => g.second = Some((now, rate)),
            Some((at, before)) if at.elapsed() >= Duration::from_millis(700) && rate >= before * 0.7 => g.open = true,
            _ => {}
        }
        g.open |= t >= Duration::from_secs(5);
        if g.open && rest < 4.0 {
            g.first = None; // kommt von selbst
        }
    }

    /// Wartet auf den Startschuss. `Some(hash)`: Das erste Stück kommt kaum voran, dieser Peer soll es zusätzlich holen.
    fn wait(&self, peer: &str) -> Option<String> {
        let start = std::time::Instant::now();
        let mut g = self.lock();
        g.waiting += 1;
        let me = g.waiting;
        while !g.open && !(me == 1 && g.second.is_some()) {
            self.judge(&mut g, start.elapsed());
            if g.open || g.second.is_some_and(|s| s.0.elapsed().as_millis() < 10) {
                self.moved.notify_all();
                continue;
            }
            g = self.moved.wait_timeout(g, Duration::from_millis(50)).unwrap_or_else(|e| e.into_inner()).0;
        }
        if !g.open || g.lead.as_deref() == Some(peer) {
            return None;
        }
        g.first.take()
    }
}

/// So lange darf ein Blob unterwegs sein, bevor ein freier Peer ihn zusätzlich holt.
const ENDGAME_WAIT: Duration = Duration::from_secs(6);

/// Ein Stück, das gerade geladen wird: seit der letzten Bestellung, und bei wem.
struct Flight {
    since: std::time::Instant,
    by: Vec<String>,
}

/// Frist für Schreibvorgänge am Blob-Port: Ein Client, der nicht liest, hält sonst Thread und Sitzungsplatz für immer.
const WRITE_TIMEOUT: Duration = Duration::from_secs(30);

pub struct Network {
    pub enabled: bool,
    pub outbound_only: bool,
    pub listen_port: u16,
    pub status: String,
    pub storage_limit_gb: u64,
    listener: Option<TcpListener>,
    listener6: Option<TcpListener>,
}

/// Wie `TcpListener::bind`, aber mit großer Warteschlange für neue Verbindungen.
/// Der Standard der Bibliothek ist klein: bei einem Schwall gleichzeitiger Verbindungen lehnt das Betriebssystem
/// sie ab, bevor die Node sie sieht.
fn bind_backlog(addr: &str) -> std::io::Result<TcpListener> {
    use socket2::{Domain, Protocol, Socket, Type};
    let sa: std::net::SocketAddr = addr
        .parse()
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidInput, e))?;
    let sock = Socket::new(Domain::for_address(sa), Type::STREAM, Some(Protocol::TCP))?;
    #[cfg(unix)]
    let _ = sock.set_reuse_address(true);
    sock.bind(&sa.into())?;
    sock.listen(1024)?;
    crate::deliver::fast_send(&sock); // gilt für alle Verbindungen, die hier ankommen
    Ok(sock.into())
}

impl Network {
    pub fn new(listen_port: u16, storage_limit_gb: u64) -> Self {
        Self {
            enabled: true,
            outbound_only: true,
            listen_port,
            status: "nicht gestartet".to_string(),
            storage_limit_gb,
            listener: None,
            listener6: None,
        }
    }

    /// Belegter Platz in `blobs/` (siehe `usage`).
    pub(crate) fn used_bytes() -> u64 {
        Self::usage().1
    }

    /// Anzahl und Bytes in `blobs/`. Eine Zählung liest das ganze Verzeichnis, deshalb gilt sie 10 Minuten, wächst beim Speichern
    /// mit und wird nach jedem Löschen verworfen. Es zählt immer nur einer, alle anderen warten auf dasselbe Ergebnis.
    pub(crate) fn usage() -> (usize, u64) {
        static SCAN: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let cached = || {
            let g = USED_CACHE.lock().unwrap_or_else(|e| e.into_inner());
            g.as_ref().filter(|(t, _, _)| t.elapsed() < Duration::from_secs(600)).map(|(_, n, v)| (*n, *v))
        };
        if let Some(u) = cached() {
            return u;
        }
        let _one = SCAN.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(u) = cached() {
            return u;
        }
        // Was während der Zählung dazukommt, kann fehlen oder doppelt sein: höchstens ein paar Blobs, bis zur nächsten Zählung.
        let (n, v) = Self::used_scan();
        *USED_CACHE.lock().unwrap_or_else(|e| e.into_inner()) = Some((std::time::Instant::now(), n, v));
        (n, v)
    }

    pub(crate) fn used_invalidate() {
        *USED_CACHE.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }

    pub(crate) fn used_add(bytes: u64) {
        if let Some((_, n, v)) = USED_CACHE.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            *n += 1;
            *v = v.saturating_add(bytes);
        }
    }

    fn used_scan() -> (usize, u64) {
        let (mut n, mut total) = (0usize, 0u64);
        for entry in crate::shelf::entries() {
            if let Ok(meta) = entry.metadata() {
                if meta.is_file() {
                    n += 1;
                    total += meta.len();
                }
            }
        }
        (n, total)
    }

    /// Warum gerade kein neuer Blob gespeichert werden kann, in Worten für die Anzeige. `None`: Platz ist da.
    pub fn no_room() -> Option<&'static str> {
        let limit = crate::config::NodeConfig::limit_gb();
        if Self::can_store(limit, MAX_BLOB as u64) {
            return None;
        }
        let full = Self::used_bytes().saturating_add(MAX_BLOB as u64) > limit.saturating_mul(1024 * 1024 * 1024);
        Some(if full {
            "Das Speicherlimit für Videos ist erreicht. Lösche Videos oder erhöhe das Limit in den Einstellungen."
        } else {
            "Auf dem Gerät ist zu wenig Platz frei. Der Node lässt immer einen Rest für das System übrig und lädt deshalb nichts Neues."
        })
    }

    fn can_store(limit_gb: u64, extra_bytes: u64) -> bool {
        let limit = limit_gb.saturating_mul(1024 * 1024 * 1024);
        let fits = |extra: u64| Self::used_bytes().saturating_add(extra) <= limit && crate::resources::room_for(extra);
        if fits(extra_bytes) {
            return true;
        }
        // Limit erreicht: löschen, was nur angesehen wurde, und wenn gewünscht auch die ältesten kompletten Videos. Fehlt nur Platz auf
        // der Platte (durch andere Programme), geht nur Angesehenes: Mehr zu löschen hülfe nicht sicher und nähme immer mehr Videos weg.
        let full = Self::used_bytes().saturating_add(extra_bytes) > limit;
        if (crate::seen::any() || full && crate::evict_run::enabled()) && crate::evict_run::make_room(limit, extra_bytes) {
            return fits(extra_bytes);
        }
        false
    }

    pub fn start(&mut self) {
        if !self.enabled {
            self.status = "deaktiviert".to_string();
            warn!("Netzwerk ist deaktiviert");
            return;
        }
        if let Ok(p) = std::env::var("LBRY_TCP_PORT") {
            if let Ok(n) = p.parse::<u16>() {
                self.listen_port = n;
            }
        }

        if crate::anon::on() {
            self.status = "Anonym-Modus: kein Listener".to_string();
            info!("Anonym-Modus: kein Listener für eingehende Verbindungen");
            return;
        }
        if crate::limits::phone() {
            self.status = "Handy: kein Listener".to_string();
            info!("Handy: kein Listener für eingehende Verbindungen");
            return;
        }
        let addr = format!("0.0.0.0:{}", self.listen_port);
        match bind_backlog(&addr) {
            Ok(listener) => {
                self.status = format!("hört auf {}", addr);
                self.listener = Some(listener);
                info!("Listener aktiv: {}", addr);
                // IPv6 zusätzlich. Auf Linux ist [::] oft schon durch 0.0.0.0 belegt (Doppelstack): dann ist das in Ordnung.
                match bind_backlog(&format!("[::]:{}", self.listen_port)) {
                    Ok(l6) => {
                        info!("Listener aktiv: [::]:{}", self.listen_port);
                        self.listener6 = Some(l6);
                    }
                    Err(e) => debug!("IPv6-Listener nicht gestartet: {}", e),
                }
                info!(
                    "Speicher: {} Bytes belegt, Limit {} GB",
                    Self::used_bytes(),
                    self.storage_limit_gb
                );
                if let Ok(text) = fs::read_to_string("peers.txt") {
                    if let Some(line) = text.lines().find(|l| !l.trim().is_empty()) {
                        self.connect_to(line.trim(), "", None);
                    }
                }
            }
            Err(e) => {
                self.status = format!("Bind fehlgeschlagen: {}", e);
                warn!("Netzwerk-Start fehlgeschlagen: {}", e);
            }
        }
    }

    /// JSON lesen bis der Puffer genau ein Wert ist. Nicht weiterlesen:
    /// danach kommen die Blob-Bytes. Deshalb erst nachsehen, was da ist (`peek`), und dann nur das eigene Stück abholen.
    fn read_json(stream: &mut TcpStream) -> Result<serde_json::Value, String> {
        let _ = stream.set_read_timeout(Some(Duration::from_secs(8)));
        let mut buf = Vec::new();
        let mut seen = [0u8; 2048];
        let started = std::time::Instant::now();
        loop {
            // Gesamtfrist je Nachricht: wer Byte für Byte tröpfelt, hält sonst den Thread ewig
            if !buf.is_empty() && started.elapsed() > Duration::from_secs(20) {
                return Err("json zu langsam".to_string());
            }
            match stream.peek(&mut seen) {
                Ok(0) => return Err("peer weg".to_string()),
                Ok(n) => {
                    let mut value = None;
                    let mut used = n;
                    for (i, c) in seen[..n].iter().enumerate() {
                        if c.is_ascii_whitespace() && buf.is_empty() {
                            continue;
                        }
                        buf.push(*c);
                        if buf.len() > MAX_JSON {
                            return Err("json zu gross".to_string());
                        }
                        // Eine Nachricht endet immer mit einer Klammer, nur dann lohnt der Versuch.
                        if *c == b'}' {
                            if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&buf) {
                                value = Some(v);
                                used = i + 1;
                                break;
                            }
                        }
                    }
                    stream.read_exact(&mut seen[..used]).map_err(|e| e.to_string())?;
                    if let Some(v) = value {
                        return Ok(v);
                    }
                }
                Err(e)
                    if e.kind() == std::io::ErrorKind::WouldBlock
                        || e.kind() == std::io::ErrorKind::TimedOut =>
                {
                    if buf.is_empty() {
                        return Err("keine Daten".to_string());
                    }
                    // Teilnachricht: weiter warten, die Gesamtfrist (20 s) oben begrenzt es.
                    continue;
                }
                Err(e) => return Err(e.to_string()),
            }
        }
    }

    fn read_peer(stream: &mut TcpStream) -> Result<PeerMsg, String> {
        let v = Self::read_json(stream)?;
        blobex::parse_value(&v)
    }

    /// Liegt der Blob hier und ist er nicht als beschädigt bekannt?
    pub(crate) fn have(hash: &str) -> bool {
        let hash = hash.trim();
        crate::shelf::exists(hash) && !crate::scrub::is_bad(hash)
    }

    /// Blob nur aus dem eigenen Speicher (auch für den Seeder der iroh-Brücke).
    pub(crate) fn local_blob(hash: &str) -> Option<Vec<u8>> {
        let hash = hash.trim();
        crate::deliver::open(hash)?.read(hash)
    }

    /// Blob senden: aus dem eigenen Speicher, sonst über die iroh-Brücke von einem verbundenen Seeder (nur mit LBRY_BRIDGE=serve).
    /// Rückgabe: Bytes des Blobs, `None`, wenn ihn hier niemand hat (dann ist noch nichts gesendet).
    fn send_ours(stream: &mut TcpStream, hash: &str) -> Result<Option<u64>, String> {
        if let Some(b) = crate::deliver::open(hash) {
            if let Some(n) = b.send(stream, hash)? {
                return Ok(Some(n));
            }
        }
        let Some(data) = crate::bridge_iroh::fetch(hash) else { return Ok(None) };
        crate::bridge_iroh::observe(hash, &data);
        let head = blobex::encode_blob_head(hash, data.len() as u64)?;
        stream
            .write_all(&head)
            .and_then(|_| stream.write_all(&data))
            .map_err(|e| format!("{e} [Blob {}.. über die Brücke, {} B]", &hash[..hash.len().min(12)], data.len()))?;
        Ok(Some(data.len() as u64))
    }

    /// Erst temp, Hash prüfen, dann Endname. Halbe Datei nie unter dem Hash.
    pub(crate) fn save_blob(limit_gb: u64, hash: &str, data: &[u8]) -> Result<(), String> {
        if data.len() > MAX_BLOB {
            return Err("blob > 2 MiB".to_string());
        }
        let got = crate::blob::hash_hex(data);
        if got != hash {
            return Err(format!("Hash falsch: {got} != {hash}"));
        }
        // Ersatz für eine beschädigte Datei: braucht keinen zusätzlichen Platz und tauscht sie in einem Schritt aus.
        let replace = crate::scrub::is_bad(hash);
        if !replace && !Self::can_store(limit_gb, data.len() as u64) {
            return Err("Speicherlimit erreicht".to_string());
        }
        let there = crate::shelf::exists(hash);
        if there && !replace {
            return Ok(());
        }
        crate::shelf::store(hash, data, there).map_err(|e| e.to_string())?;
        crate::blobindex::added(hash, data.len() as u64);
        crate::deliver::stored(hash);
        if there {
            Self::used_invalidate();
            crate::scrub::repaired(hash);
            return Ok(());
        }
        Self::used_add(data.len() as u64);
        info!("gespeichert {} ({} B)", hash, data.len());
        Ok(())
    }

    fn send_have(stream: &mut TcpStream, hash: &str, peer: &str) -> Result<u64, String> {
        // Zensus: Sonderanfrage nach dem festen Pseudo-Hash, die Antwort ist der Bericht (zählt nicht als ausgelieferter Blob).
        if hash.trim() == crate::census::pseudo_hash() {
            let raw = match crate::census::answer(&ip_of(peer)) {
                Some(b) => blobex::encode_blob_reply(hash.trim(), &b)?,
                None => blobex::encode_miss(hash.trim())?,
            };
            stream.write_all(&raw).map_err(|e| format!("{e} [Zensus]"))?;
            let _ = stream.flush();
            return Ok(0);
        }
        // Feed: ebenso die Frage nach der Feed-ID dieses Nodes (Einstieg für andere, siehe feed_meet.rs).
        if hash.trim() == crate::feed_meet::pseudo_hash() {
            let raw = match crate::feed_meet::answer(&ip_of(peer)) {
                Some(b) => blobex::encode_blob_reply(hash.trim(), &b)?,
                None => blobex::encode_miss(hash.trim())?,
            };
            stream.write_all(&raw).map_err(|e| format!("{e} [Feed]"))?;
            let _ = stream.flush();
            return Ok(0);
        }
        let sent = Self::send_ours(stream, hash.trim()).inspect_err(|e| {
            if !e.starts_with(crate::deliver::DAMAGED) {
                crate::stats::blob_cut(peer);
            }
        })?;
        if let Some(n) = sent {
            let _ = stream.flush();
            info!("Blob gesendet: {} ({} B) an {}", hash, n, peer);
            crate::onramp_cache::touch(hash);
            crate::stats::blob_sent(peer, n);
            crate::traffic::tx(peer, n);
            crate::stats::blob_hash_sent(hash);
            crate::viewcount::sent(hash);
            return Ok(n);
        } else {
            crate::stats::blob_missed(peer);
            let raw = blobex::encode_miss(hash)?;
            stream.write_all(&raw).map_err(|e| format!("{e} [Blob {}.. nicht vorhanden]", &hash[..hash.len().min(12)]))?;
            let _ = stream.flush();
            info!("nicht da: {}", hash);
        }
        Ok(0)
    }

    /// Ein Stück für jemanden, der über iroh direkt verbunden ist (mesh.rs). Es gelten dieselben Grenzen wie am TCP-Port.
    pub(crate) fn give(hash: &str, peer: &str) -> Result<Vec<u8>, &'static str> {
        let ip = ip_of(peer);
        if ip_over_limit(&ip) || !is_local(&ip) && !crate::bridge_iroh::direct_allowed() {
            warn!("Tageslimit erreicht für {}, Blob {} nicht geliefert", ip, hash);
            return Err("Tageslimit");
        }
        Self::local_blob(hash).ok_or_else(|| {
            crate::stats::blob_missed(peer);
            crate::mesh::HAVE_NOT
        })
    }

    /// Zählt es, sobald es drüben ist (`done`) oder abgebrochen wurde.
    pub(crate) fn given(hash: &str, peer: &str, n: u64, done: bool) {
        if !done {
            crate::stats::blob_cut(peer);
            return;
        }
        info!("Blob gesendet: {} ({} B) an {} (iroh)", hash, n, peer);
        let ip = ip_of(peer);
        ip_add_sent(&ip, n);
        if !is_local(&ip) {
            crate::bridge_iroh::direct_sent(n);
        }
        crate::stats::blob_sent(peer, n);
        crate::traffic::tx(peer, n);
        crate::stats::blob_hash_sent(hash);
        crate::viewcount::sent(hash);
    }

    fn send_available(stream: &mut TcpStream, hashes: &[String]) -> Result<(), String> {
        let have: Vec<String> = hashes
            .iter()
            .filter(|h| {
                if Self::have(h) {
                    return true;
                }
                {
                    return crate::bridge_iroh::has(h.trim());
                }
                false
            })
            .cloned()
            .collect();
        let raw = blobex::encode_available(&have)?;
        stream.write_all(&raw).map_err(|e| format!("{e} [Verfuegbarkeitsfrage: {} von {}]", have.len(), hashes.len()))?;
        let _ = stream.flush();
        info!("available {} von {}", have.len(), hashes.len());
        Ok(())
    }

    /// Eine Bestellung auf einer offenen Session. Fehler = dieser Peer hat ihn nicht.
    fn fetch_on(limit_gb: u64, link: &mut Link, hash: &str) -> Result<(), String> {
        Self::fetch_gated(limit_gb, link, hash, None)
    }

    /// Wie `fetch_on`, meldet dem Startschuss für die übrigen Verbindungen, wie weit es ist.
    fn fetch_gated(limit_gb: u64, link: &mut Link, hash: &str, gate: Option<&Gate>) -> Result<(), String> {
        let hash = hash.trim();
        if Self::have(hash) {
            info!("schon da {}", hash);
            return Ok(());
        }
        info!("bestelle {}", hash);
        let asked = std::time::Instant::now();
        let mut answer;
        let (n, from): (usize, &mut dyn Read) = match link {
            Link::Tcp(stream) => (Self::order(stream, hash)?, stream),
            Link::Iroh(l) => {
                answer = l.ask(hash)?;
                (answer.len, &mut answer)
            }
        };
        let mut buf = vec![0u8; n];
        let (window, least, max) = (Duration::from_secs(20), 64 * 1024, Duration::from_secs(300));
        match gate {
            None => read_progress(from, &mut buf, window, least, max)?,
            Some(gate) => read_progress(&mut Counted { from, gate, len: n as u64, got: 0, asked, first: None }, &mut buf, window, least, max)?,
        }
        if let Some(a) = link.addr() {
            crate::traffic::rx(&a, n as u64);
        }
        Self::save_blob(limit_gb, hash, &buf)
    }

    /// Bestellt ein Stück über TCP. Zurück: seine Größe, danach kommen die Daten.
    fn order(stream: &mut TcpStream, hash: &str) -> Result<usize, String> {
        let raw = blobex::encode_request(hash)?;
        stream.write_all(&raw).map_err(|e| e.to_string())?;
        let _ = stream.flush();
        match Self::read_peer(stream)? {
            PeerMsg::Incoming(k) => {
                if !k.error.is_empty() || k.length == 0 {
                    return Err(format!("miss {}: {}", hash, k.error));
                }
                if k.blob_hash != hash {
                    return Err(format!("antwort hash {} != {}", k.blob_hash, hash));
                }
                let n = k.length as usize;
                if n > MAX_BLOB {
                    return Err("length > 2 MiB".to_string());
                }
                Ok(n)
            }
            // So sagt das lbry-sdk, dass es den Blob nicht hat: eine leere Liste, sonst nichts
            PeerMsg::Other => Err(format!("miss {hash}: hat der Peer nicht")),
            PeerMsg::Available(_) | PeerMsg::Hello | PeerMsg::RequestBlob(_) | PeerMsg::RequestBlobs(_) => Err(format!("keine blob-antwort fuer {}", hash)),
        }
    }

    /// Holt den Zensus-Bericht eines anderen Nodes (Sonderanfrage nach dem Pseudo-Hash). Gibt die Rohbytes zurück.
    pub(crate) fn fetch_census(address: &str) -> Result<Vec<u8>, String> {
        Self::fetch_special(address, &crate::census::pseudo_hash())
    }

    /// Kleine Sonderantwort (Zensus, Feed-ID) unter einem festen Pseudo-Hash.
    pub(crate) fn fetch_special(address: &str, hash: &str) -> Result<Vec<u8>, String> {
        let mut st = Self::connect_tcp(address)?;
        let raw = blobex::encode_request(hash)?;
        st.write_all(&raw).map_err(|e| e.to_string())?;
        let _ = st.flush();
        match Self::read_peer(&mut st)? {
            PeerMsg::Incoming(k) => {
                if !k.error.is_empty() || k.length == 0 {
                    return Err("keine Auskunft (Node meldet nicht oder ist ein anderer Client)".to_string());
                }
                if k.blob_hash != hash {
                    return Err("falsche Antwort".to_string());
                }
                let n = k.length as usize;
                if n > 64 * 1024 {
                    return Err("Bericht zu groß".to_string());
                }
                let mut buf = vec![0u8; n];
                read_progress(&mut st, &mut buf, Duration::from_secs(20), 64 * 1024, Duration::from_secs(60))?;
                Ok(buf)
            }
            _ => Err("keine Blob-Antwort".to_string()),
        }
    }

    fn peer_list(first: &str) -> Vec<String> {
        let mut out = Vec::new();
        let push = |out: &mut Vec<String>, s: &str| {
            let s = s.trim();
            if !s.is_empty() && !out.iter().any(|x| x == s) {
                out.push(s.to_string());
            }
        };
        push(&mut out, first);
        if let Ok(text) = fs::read_to_string("peers.txt") {
            for line in text.lines() {
                push(&mut out, line);
            }
        }
        out
    }

    /// Hash bei diesem Peer, bei Fehlanzeige der nächste aus peers.txt.
    /// Nur für den einen SD-Hash. Die Folge läuft über fetch_stream, gern auf der Verbindung, die hier übrig bleibt.
    fn fetch_blob(&self, peers: &[String], hash: &str) -> Result<Option<Conn>, String> {
        let hash = hash.trim();
        if hash.len() < 32 {
            return Err("hash zu kurz".to_string());
        }
        if Self::have(hash) {
            info!("schon da {}", hash);
            return Ok(None);
        }
        Self::fetch_race(self.storage_limit_gb, peers, None, hash).map(|(conn, _)| Some(conn))
    }

    /// Holt einen Blob von dem Peer, der ihn zuerst liefert (siehe `race`). Zurück: dessen offene Verbindung und wer es nicht konnte.
    fn fetch_race(limit: u64, peers: &[String], more: Option<&std::sync::mpsc::Receiver<Vec<String>>>, hash: &str) -> Result<(Conn, Vec<String>), String> {
        let hash = hash.to_string();
        race(peers, more, move |peer, done| {
            info!("fetch {} @ {}", hash, peer);
            let r = Self::connect_peer(peer).and_then(|mut st| {
                if done.load(std::sync::atomic::Ordering::SeqCst) {
                    return Err("schon da".into());
                }
                Self::fetch_on(limit, &mut st, &hash).map(|_| (peer.to_string(), st))
            });
            if let Err(e) = &r {
                info!("miss {} @ {}: {}", hash, peer, e);
            }
            r
        })
    }

    fn connect_peer(address: &str) -> Result<Link, String> {
        match crate::mesh::id_of(address) {
            Some(id) => crate::mesh::connect(id).map(Link::Iroh),
            None => Self::connect_tcp(address).map(Link::Tcp),
        }
    }

    fn connect_tcp(address: &str) -> Result<TcpStream, String> {
        if crate::anon::on() {
            let s = crate::anon::connect_str(address, Duration::from_secs(20))?;
            let _ = s.set_read_timeout(Some(Duration::from_secs(20)));
            let _ = s.set_write_timeout(Some(WRITE_TIMEOUT));
            return Ok(s);
        }
        let addr = address
            .parse()
            .map_err(|e| format!("adresse {address}: {e}"))?;
        // ein Versuch mit 3 s: ein toter Peer bremst nicht mehr 17 s lang
        match TcpStream::connect_timeout(&addr, Duration::from_secs(3)) {
            Ok(s) => {
                let _ = s.set_read_timeout(Some(Duration::from_secs(8)));
                let _ = s.set_write_timeout(Some(WRITE_TIMEOUT));
                let _ = s.set_nodelay(true);
                info!("verbunden {}", address);
                Ok(s)
            }
            Err(e) => {
                warn!("connect {}: {}", address, e);
                Err(e.to_string())
            }
        }
    }

    /// SD ist ein Blob. Danach jeder blob_hash mit length > 0, der fehlt.
    /// Eine Session pro Peer, Peers gleichzeitig. TcpListener ist nicht Sync,
    /// deshalb nur das Limit in den Thread, nicht &self.
    /// Nächster Blob ab der Abspielposition (gesetzt vom Player über `set_playhead`), der noch fehlt und keinem Peer gehört.
    fn playhead_pick(sd: &str, by_pos: &[String], claimed: &std::sync::Mutex<std::collections::HashSet<String>>) -> Option<String> {
        let p = playhead_get(sd)?;
        let mut c = claimed.lock().ok()?;
        for h in by_pos.iter().skip(p).take(24) {
            if !Self::have(h) && !c.contains(h) {
                c.insert(h.clone());
                return Some(h.clone());
            }
        }
        None
    }

    /// Endspiel: Wenn nichts Neues mehr ansteht, holt ein freier Peer die noch offenen Blobs zusätzlich
    /// (wer zuerst fertig ist, gewinnt; save_blob prüft den Hash und schreibt über eine eigene Teildatei, Doppelte sind unschädlich).
    /// Jeder Blob wird höchstens zweimal zusätzlich angefragt, und erst, wenn er schon `ENDGAME_WAIT` unterwegs ist: Was gerade
    /// normal ankommt, ein zweites Mal zu laden, kostet nur Datenvolumen. Bei einem Seeder über iroh teilen sich alle eine Verbindung:
    /// Dasselbe Stück dort noch einmal zu bestellen, bremst nur. `Err(true)` = warten, `Err(false)` = nichts mehr zu tun.
    fn endgame_pick(by_pos: &[String], flying: &std::sync::Mutex<std::collections::HashMap<String, Flight>>, peer: &str) -> Result<String, bool> {
        let mut f = flying.lock().map_err(|_| false)?;
        let one_line = crate::mesh::id_of(peer).is_some();
        let mut wait = false;
        for h in by_pos {
            if let Some(x) = f.get_mut(h) {
                if x.by.len() > 2 || Self::have(h) {
                    continue;
                }
                if x.since.elapsed() >= ENDGAME_WAIT && !(one_line && x.by.iter().any(|p| p == peer)) {
                    x.by.push(peer.to_string());
                    x.since = std::time::Instant::now();
                    return Ok(h.clone());
                }
                wait = true;
            }
        }
        Err(wait)
    }


    /// `conn`: Verbindung, die vom SD-Blob noch offen ist. `since`: Stand von `cancels` zu Beginn des Auftrags.
    fn fetch_stream(&self, peers: &[String], sd_hash: &str, mut conn: Option<Conn>, since: u64) -> Result<(), String> {
        let sd_hash = sd_hash.trim().to_string();
        if sd_hash.len() < 32 {
            return Err("hash zu kurz".to_string());
        }
        if !Self::have(&sd_hash) {
            conn = self.fetch_blob(peers, &sd_hash)?;
        }
        let mut want = vec![sd_hash.clone()];
        let mut nums: std::collections::HashMap<String, i64> = std::collections::HashMap::new();
        if let Ok(raw) = crate::shelf::read(&sd_hash) {
            if let Ok(sd) = blobex::decode_sd(&raw) {
                info!("SD erkannt, {} Einträge", sd.blobs.len());
                let mut entries = sd.blobs.clone();
                entries.sort_by_key(|e| e.blob_num);
                for e in entries {
                    if e.length == 0 || e.blob_hash.trim().is_empty() {
                        info!("SD-Ende #{} length 0, kein Request", e.blob_num);
                        continue;
                    }
                    info!("SD-Blob #{} {} ({} B)", e.blob_num, e.blob_hash, e.length);
                    nums.insert(e.blob_hash.trim().to_string(), e.blob_num as i64);
                    want.push(e.blob_hash);
                }
            } else {
                info!("kein SD, nur der eine Blob {}", sd_hash);
            }
        }
        let peers = peers.to_vec();
        let limit = self.storage_limit_gb;
        // Reihenfolge: erster Teil, dann der letzte (MP4-Index liegt oft am Ende), dann der Rest. Peers teilen sich die Liste.
        let mut order: Vec<String> = want.iter().filter(|h| **h != sd_hash).cloned().collect();
        if order.len() > 2 {
            let last = order.pop().unwrap_or_default();
            order.insert(1, last);
        }
        let next = std::sync::atomic::AtomicUsize::new(0);
        let retry: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
        // Blobs in Videoreihenfolge und bereits vergebene Blobs (für das Anspringen der Abspielposition)
        let by_pos: Vec<String> = want.iter().filter(|h| **h != sd_hash).cloned().collect();
        let claimed: std::sync::Mutex<std::collections::HashSet<String>> = std::sync::Mutex::new(std::collections::HashSet::new());
        // Was schon da ist, für die Anzeige. Im Endspiel laden zwei dasselbe Stück, gezählt wird es einmal
        let landed: std::collections::HashSet<String> = by_pos.iter().filter(|h| Self::have(h)).cloned().collect();
        crate::stats::job_part(&sd_hash, landed.len(), by_pos.len());
        let landed = std::sync::Mutex::new(landed);
        let count = |h: &str| {
            if landed.lock().map(|mut l| l.insert(h.to_string())).unwrap_or(false) {
                crate::stats::job_got(&sd_hash);
            }
        };
        // Gerade unterwegs
        let flying: std::sync::Mutex<std::collections::HashMap<String, Flight>> = std::sync::Mutex::new(std::collections::HashMap::new());
        // Wenige Peers: mehrere Verbindungen je Peer, sonst holt jeder Peer die Blobs nur einzeln nacheinander
        // und die Wartezeit je Blob (Laufzeit der Leitung) bestimmt das Tempo. Mehr Peers: je einer genügt.
        let per_peer = match peers.len() {
            0 | 1 => 3,
            2 => 2,
            _ => 1,
        };
        let workers: Vec<String> = peers.iter().flat_map(|p| std::iter::repeat(p.clone()).take(per_peer)).collect();
        let (gate, conn) = (Gate::default(), std::sync::Mutex::new(conn));
        thread::scope(|s| {
            for peer in &workers {
                let peer = peer.clone();
                let sd_h = sd_hash.clone();
                let nums = &nums;
                let order = &order;
                let next = &next;
                let retry = &retry;
                let by_pos = &by_pos;
                let claimed = &claimed;
                let flying = &flying;
                let count = &count;
                let (gate, conn) = (&gate, &conn);
                s.spawn(move || {
                    let kept = {
                        let mut c = conn.lock().unwrap_or_else(|e| e.into_inner());
                        if c.as_ref().is_some_and(|c| c.0 == peer) { c.take() } else { None }
                    };
                    let mut kept_used = kept.is_some();
                    let mut stream = match kept.map(|c| Ok(c.1)).unwrap_or_else(|| Network::connect_peer(&peer)) {
                        Ok(st) => st,
                        Err(e) => {
                            warn!("connect {}: {}", peer, e);
                            return;
                        }
                    };
                    let _conn = crate::traffic::conn_open("out", &stream.addr().unwrap_or_else(|| peer.clone()));
                    let shown = crate::mesh::shown(&peer);
                    // Verbunden wird sofort, bestellt erst, wenn das erste Stück da ist
                    let mut lead = gate.lead(&peer);
                    let mut extra = if lead { None } else { gate.wait(&peer) };
                    // Was dieser Peer nicht hat, und wie oft er zuletzt in Folge passen musste
                    let (mut lacks, mut misses) = (std::collections::HashSet::new(), 0);
                    loop {
                        if cancels(&sd_h) != since {
                            break; // Stream wurde gelöscht oder angehalten: nicht weiter laden
                        }
                        let mut endgame = extra.is_some();
                        let hash = if let Some(h) = extra.take() {
                            info!("erstes Stück zusätzlich {} @ {}", h, peer);
                            h
                        } else {
                            let r = retry.lock().ok().and_then(|mut q| q.iter().rposition(|h| !lacks.contains(h)).map(|i| q.remove(i)));
                            match r {
                                Some(h) => h,
                                None => match Network::playhead_pick(&sd_h, by_pos, claimed) {
                                    Some(h) => h,
                                    None => {
                                        // sonst der Reihe nach; schon vergebene überspringen
                                        let mut got = None;
                                        loop {
                                            let i = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                                            match order.get(i) {
                                                Some(h) => {
                                                    if claimed.lock().map(|mut c| c.insert(h.clone())).unwrap_or(true) {
                                                        got = Some(h.clone());
                                                        break;
                                                    }
                                                }
                                                None => break,
                                            }
                                        }
                                        match got {
                                            Some(h) => h,
                                            None => match Network::endgame_pick(by_pos, flying, &peer) {
                                                Ok(h) => {
                                                    endgame = true;
                                                    info!("endspiel {} @ {}", h, peer);
                                                    h
                                                }
                                                Err(true) => {
                                                    // Andere laden noch: bereitbleiben, falls einer hängt oder abbricht
                                                    std::thread::sleep(Duration::from_millis(250));
                                                    continue;
                                                }
                                                Err(false) => break,
                                            },
                                        }
                                    }
                                },
                            }
                        };
                        if Network::have(&hash) {
                            count(&hash);
                            continue;
                        }
                        let num = nums.get(hash.trim()).copied().unwrap_or(-1);
                        if !endgame {
                            if let Ok(mut f) = flying.lock() {
                                f.insert(hash.clone(), Flight { since: std::time::Instant::now(), by: vec![peer.clone()] });
                            }
                        }
                        crate::blobtrack::begin(&hash, &sd_h, num, shown);
                        let t0 = std::time::Instant::now();
                        if lead {
                            gate.begin(&hash);
                        }
                        let mut r = Network::fetch_gated(limit, &mut stream, &hash, lead.then_some(gate));
                        if r.is_err() && (std::mem::take(&mut kept_used) || stream.again()) {
                            // Die übernommene Verbindung taugt nicht mehr, oder dem Seeder zu Hause ist das Netz kurz weggebrochen: einmal neu
                            if let Ok(st) = Network::connect_peer(&peer) {
                                stream = st;
                                r = Network::fetch_on(limit, &mut stream, &hash);
                            }
                        }
                        kept_used = false;
                        if std::mem::take(&mut lead) {
                            gate.open();
                        }
                        let ms = t0.elapsed().as_millis() as u64;
                        match r {
                            Ok(()) => {
                                let bytes = fs::metadata(crate::shelf::path(&hash)).map(|m| m.len()).unwrap_or(0);
                                crate::blobtrack::end(&hash, &sd_h, num, shown, None, bytes, ms);
                                count(&hash);
                                misses = 0;
                            }
                            Err(e) => {
                                crate::blobtrack::end(&hash, &sd_h, num, shown, Some(&e), 0, ms);
                                info!("miss {} @ {}: {}", hash, peer, e);
                                if !endgame {
                                    if let Ok(mut f) = flying.lock() {
                                        f.remove(&hash);
                                    }
                                    if let Ok(mut q) = retry.lock() {
                                        q.push(hash.clone());
                                    }
                                }
                                // Fehlt ihm nur dieses Stück, geht es mit den nächsten weiter. Nach dreien in Folge hat er wohl auch den Rest nicht
                                misses += 1;
                                if misses >= 3 || crate::blobtrack::classify(&e) != "missing" {
                                    break;
                                }
                                lacks.insert(hash);
                            }
                        }
                    }
                    if lead {
                        gate.open(); // es gab nichts zu holen
                    }
                });
            }
        });
        if cancels(&sd_hash) != since {
            // Gelöscht, während noch Stücke unterwegs waren: Die gehören jetzt niemandem mehr, außer jemand hat das Video seitdem neu
            // bestellt. Nur angehalten: Alles bleibt liegen
            if gone_for_good(&sd_hash) {
                by_pos.iter().filter(|h| crate::shelf::remove(h).is_some()).for_each(|h| crate::blobindex::removed(h));
                Self::used_invalidate();
            }
            return Err("abgebrochen".to_string());
        }
        // Nachfassen: was bei einem Peer fehlte und nicht mehr drankam, wird bei allen Peers gleichzeitig neu versucht
        let left: Vec<String> = retry.lock().map(|q| q.clone()).unwrap_or_default();
        for h in left {
            if !Self::have(&h) {
                info!("nachfassen {}", h);
                let _ = self.fetch_blob(&peers, &h);
            }
            if Self::have(&h) {
                count(&h);
            }
        }
        if !Self::have(&sd_hash) {
            return Err("sd fehlt".to_string());
        }
        if let Ok(raw) = crate::shelf::read(&sd_hash) {
            if let Ok(sd) = blobex::decode_sd(&raw) {
                let complete = sd.blobs.iter().all(|e| {
                    e.length == 0
                        || e.blob_hash.trim().is_empty()
                        || Self::have(e.blob_hash.trim())
                });
                // Die zusammengebaute Kopie (out-*) verdoppelt den Platz auf der Systemplatte und wird von der UI nicht gelesen
                // (die baut bei Bedarf selbst in export/ zusammen). Nur noch auf ausdrücklichen Wunsch: LBRY_OUT_FILES=1.
                if complete && std::env::var("LBRY_OUT_FILES").map(|v| v == "1").unwrap_or(false) {
                    let name = format!("out-{}", crate::streams::file_name(&sd, &sd_hash));
                    match blobex::assemble_sd(&sd_hash, &name) {
                        Ok(n) => info!("assembled {} {}", name, n),
                        Err(e) => warn!("assemble {}: {}", name, e),
                    }
                }
            }
        }
        Ok(())
    }

    pub fn connect_to(&self, address: &str, _from_id: &str, get_hash: Option<String>) {
        info!("Outbound zu {}", address);
        let local_peers = Self::peer_list(address);
        let hashes: Vec<String> = if let Some(h) = get_hash {
            vec![h]
        } else {
            match fs::read_to_string("want.txt") {
                Ok(text) => text
                    .lines()
                    .map(str::trim)
                    .filter(|h| h.len() >= 32)
                    .map(str::to_string)
                    .collect(),
                Err(e) => {
                    warn!("want.txt nicht gelesen: {}", e);
                    Vec::new()
                }
            }
        };
        if hashes.is_empty() {
            warn!("nichts zu bestellen (want.txt leer, kein Hash-Argument)");
            return;
        }
        // Auf die DHT warten (max. 90 s), dann pro Hash zusätzliche Peers dort suchen.
        let dht_ready = crate::dht::wait_ready(Duration::from_secs(90));
        for hash in hashes {
            info!("want {}", hash);
            let mut peers = local_peers.clone();
            if dht_ready {
                let found = crate::dht::find_peers(&hash);
                info!("DHT: {} Peers für {}", found.len(), hash);
                for p in found {
                    if !peers.contains(&p) {
                        peers.push(p);
                    }
                }
            }
            if peers.is_empty() {
                warn!("keine Peers für {}", hash);
                continue;
            }
            if let Err(e) = self.fetch_stream(&peers, &hash, None, cancels(&hash)) {
                warn!("stream {}: {}", hash, e);
            }
        }
    }

    /// Verbindungen annehmen. Je Adresse (IPv4, IPv6) wartet ein Thread, bis das Betriebssystem ihn weckt: Er antwortet sofort
    /// und kostet in Ruhe keine Rechenzeit. (Früher sah eine Schleife alle 2 bis 50 ms nach, ob jemand da ist.)
    pub fn run_loop(&self) {
        info!("Node läuft. Beenden mit Strg+C");
        thread::scope(|s| {
            if let Some(l) = self.listener6.as_ref() {
                let _ = thread::Builder::new().name("annahme-v6".into()).spawn_scoped(s, move || accept_loop(l));
            }
            match self.listener.as_ref() {
                Some(l) => accept_loop(l),
                None => loop {
                    thread::sleep(Duration::from_secs(3600));
                },
            }
        });
    }

    pub fn print_status(&self) {
        println!("Network Status");
        println!("--------------");
        println!("Aktiv:          {}", self.enabled);
        println!("Outbound-only:  {}", self.outbound_only);
        println!("Port:           {}", self.listen_port);
        println!("Status:         {}", self.status);
        println!();
    }
}

/// Zählt offene Peer-Sitzungen, damit stumme Verbindungen den Server nicht füllen können.
fn accept_loop(l: &TcpListener) {
    loop {
        match l.accept() {
            Ok((stream, addr)) => accepted(stream, addr),
            // Der Client war schneller wieder weg, als wir ihn annehmen konnten
            Err(e) if matches!(e.kind(), std::io::ErrorKind::Interrupted | std::io::ErrorKind::ConnectionAborted | std::io::ErrorKind::ConnectionReset) => {}
            Err(e) => {
                warn!("Accept-Fehler: {}", e);
                thread::sleep(Duration::from_millis(500));
            }
        }
    }
}

/// Belegter Platz einer eingehenden Verbindung. Wird frei, sobald die Verbindung endet, auch bei einem Absturz ihres Threads.
pub(crate) struct Slot(String);
impl Drop for Slot {
    fn drop(&mut self) {
        ACTIVE_SESSIONS.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
        with_usage(&self.0, |e| e.2 = e.2.saturating_sub(1));
    }
}

/// Platz für einen Besucher, falls noch einer frei ist: insgesamt und für seine Adresse.
pub(crate) fn seat(peer: &str) -> Option<Slot> {
    if ACTIVE_SESSIONS.load(std::sync::atomic::Ordering::SeqCst) >= crate::limits::max_sessions() {
        warn!("zu viele offene Verbindungen, {} abgewiesen", peer);
        return None;
    }
    let ipk = ip_of(peer);
    let too_many = with_usage(&ipk, |e| {
        if !is_local(&ipk) && e.2 >= crate::limits::max_per_ip() { true } else { e.2 += 1; false }
    });
    if too_many {
        warn!("zu viele Verbindungen von {}, abgewiesen", ipk);
        return None;
    }
    ACTIVE_SESSIONS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    Some(Slot(ipk))
}

fn accepted(stream: TcpStream, addr: std::net::SocketAddr) {
    if !crate::settings::node_on() || crate::settings::viewer() {
        return;
    }
    debug!("Eingehende Verbindung von {}", addr);
    let peer_addr = addr.to_string();
    let Some(slot) = seat(&peer_addr) else { return };
    let started = crate::thr::try_spawn(move || {
        let slot = slot;
        let _ = stream.set_read_timeout(Some(Duration::from_secs(8)));
        let _ = stream.set_write_timeout(Some(WRITE_TIMEOUT));
        let _ = stream.set_nodelay(true);
        crate::stats::session_open(&peer_addr);
        crate::feed_meet::inbound(&slot.0);
        crate::way::inbound(&slot.0, &crate::bridge_iroh::own_ip());
        let _conn = crate::traffic::conn_open("in", &peer_addr);
        peer_session(stream, &peer_addr);
    });
    if let Err(e) = started {
        warn!("{} abgewiesen, das System erlaubt keinen weiteren Thread: {}", addr, e);
    }
}

static ACTIVE_SESSIONS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Aktuell offene Peer-Sitzungen (für die Laststatistik).
pub fn active_sessions() -> usize {
    ACTIVE_SESSIONS.load(std::sync::atomic::Ordering::SeqCst)
}
/// Gleichzeitige Verbindungen pro Fremd-IP.

/// Zähler pro IP: (Tag, gesendete Bytes heute, offene Verbindungen).
static IP_USAGE: std::sync::Mutex<Option<std::collections::HashMap<String, (u64, u64, usize)>>> =
    std::sync::Mutex::new(None);

pub fn ip_of(peer: &str) -> String {
    peer.rsplit_once(':').map(|(a, _)| a.to_string()).unwrap_or_else(|| peer.to_string())
}

fn day_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() / 86400)
        .unwrap_or(0)
}

/// Tageslimit pro IP in Bytes (0 = unbegrenzt). Vorrang: Einstellung `peer_daily_gb` > LBRY_IP_DAILY_MB > 4096 MB.
/// Der Wert wird 5 s gemerkt, weil die Einstellungsdatei sonst bei jedem gelieferten Blob gelesen würde.
fn daily_limit() -> u64 {
    static C: std::sync::Mutex<Option<(std::time::Instant, u64)>> = std::sync::Mutex::new(None);
    if let Ok(g) = C.lock() {
        if let Some((t, v)) = *g {
            if t.elapsed() < std::time::Duration::from_secs(5) {
                return v;
            }
        }
    }
    let v = match crate::settings::get("peer_daily_gb").and_then(|x| x.parse::<u64>().ok()) {
        Some(gb) => gb.saturating_mul(1024 * 1024 * 1024),
        None => std::env::var("LBRY_IP_DAILY_MB").ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or(4096).saturating_mul(1024 * 1024),
    };
    if let Ok(mut g) = C.lock() {
        *g = Some((std::time::Instant::now(), v));
    }
    v
}

fn with_usage<R>(ip: &str, f: impl FnOnce(&mut (u64, u64, usize)) -> R) -> R {
    let mut g = IP_USAGE.lock().unwrap_or_else(|e| e.into_inner());
    let map = g.get_or_insert_with(Default::default);
    if map.len() > 2000 {
        let d = day_now();
        map.retain(|_, v| v.0 == d || v.2 > 0);
    }
    let e = map.entry(ip.to_string()).or_insert((day_now(), 0, 0));
    if e.0 != day_now() {
        e.0 = day_now();
        e.1 = 0;
    }
    f(e)
}

fn is_local(ip: &str) -> bool {
    ip.starts_with("127.") || ip == "::1" || ip == "[::1]"
}

fn ip_over_limit(ip: &str) -> bool {
    let lim = daily_limit();
    lim > 0 && !is_local(ip) && with_usage(ip, |e| e.1 >= lim)
}

fn ip_add_sent(ip: &str, n: u64) {
    with_usage(ip, |e| e.1 += n);
}
/// So viele aufeinanderfolgende Leerläufe (je 8 s ohne ein Byte) sind erlaubt, dann wird die Sitzung beendet.
const MAX_IDLE_TIMEOUTS: u32 = 4;

fn peer_session(mut stream: TcpStream, peer: &str) {
    let start = std::time::Instant::now();
    let mut sum = SessionSum { who: Who::Scanner, blobs: 0, bytes: 0, reason: "" };
    peer_loop(&mut stream, peer, &mut sum);
    let own = sum.blobs == 0 && crate::dht::own_ips().iter().any(|a| a.to_string() == ip_of(peer));
    crate::stats::session_close(if own { Who::Own } else { sum.who });
    info!(
        "Sitzung {} Ende: {} nach {:.1} s, {} Blobs, {} B gesendet",
        peer,
        if sum.reason.is_empty() { "unbekannt" } else { sum.reason },
        start.elapsed().as_secs_f32(),
        sum.blobs,
        sum.bytes
    );
}

struct SessionSum {
    who: Who,
    blobs: u32,
    bytes: u64,
    reason: &'static str,
}

/// Fragen, die nur andere LBRY Oxide stellen: nach dem Einstieg in den Feed und nach dem Zensus-Bericht.
fn oxide_question(hash: &str) -> Option<&'static str> {
    match hash.trim() {
        h if h == crate::feed_meet::pseudo_hash() => Some("feed"),
        h if h == crate::census::pseudo_hash() => Some("census"),
        _ => None,
    }
}

fn peer_loop(stream: &mut TcpStream, peer: &str, sum: &mut SessionSum) {
    let asks_video = |sum: &mut SessionSum| {
        if sum.who != Who::Peer {
            sum.who = Who::Peer;
            crate::stats::session_valid(peer);
        }
    };
    let ip = ip_of(peer);
    let mut idle = 0u32;
    loop {
        let res = Network::read_peer(stream);
        if res.is_ok() {
            idle = 0;
        }
        match res {
            Ok(PeerMsg::RequestBlob(hash)) => {
                match oxide_question(&hash) {
                    Some(what) => {
                        crate::stats::session_oxide(peer, what);
                        if sum.who == Who::Scanner {
                            sum.who = Who::Oxide;
                        }
                    }
                    None => asks_video(sum),
                }
                if ip_over_limit(&ip) || !is_local(&ip) && !crate::bridge_iroh::direct_allowed() {
                    warn!("Tageslimit erreicht für {}, Blob {} nicht geliefert", ip, hash);
                    sum.reason = "Tageslimit";
                    if let Ok(raw) = blobex::encode_miss(&hash) {
                        let _ = stream.write_all(&raw);
                    }
                    break;
                }
                match Network::send_have(stream, &hash, peer) {
                    Ok(n) => {
                        if n > 0 {
                            sum.blobs += 1;
                            sum.bytes += n;
                            ip_add_sent(&ip, n);
                            if !is_local(&ip) {
                                crate::bridge_iroh::direct_sent(n);
                            }
                        }
                    }
                    Err(e) => {
                        warn!("antwort an {}: {}", peer, e);
                        sum.reason = if e.starts_with(crate::deliver::DAMAGED) { "Blob beschädigt" } else { "Schreibfehler (Client hat abgebrochen)" };
                        break;
                    }
                }
            }
            Ok(PeerMsg::RequestBlobs(hashes)) => {
                asks_video(sum);
                if let Err(e) = Network::send_available(stream, &hashes) {
                    warn!("available: {}", e);
                    sum.reason = "Schreibfehler";
                    break;
                }
            }
            Ok(PeerMsg::Hello) => {
                info!("version-json ignoriert (kein Peer-Handshake)");
            }
            Ok(PeerMsg::Incoming(_)) | Ok(PeerMsg::Available(_)) => {
                info!("client-antwort auf server-socket, ignoriere");
            }
            Ok(PeerMsg::Other) => {
                info!("unbekanntes json");
            }
            Err(e) if e == "keine Daten" => {
                idle += 1;
                if idle >= MAX_IDLE_TIMEOUTS {
                    info!("Leerlauf, Verbindung beendet");
                    sum.reason = "Leerlauf";
                    break;
                }
                continue;
            }
            Err(e) if e == "peer weg" => {
                debug!("Peer weg");
                sum.reason = "Client hat geschlossen";
                break;
            }
            Err(e) => {
                if e.starts_with("json ") {
                    // unvollständige oder fremde Daten (meist Scanner): kein Grund zur Warnung
                    info!("lesen: {} (vermutlich kein LBRY-Peer)", e);
                } else {
                    warn!("lesen: {}", e);
                }
                sum.reason = "Lesefehler";
                break;
            }
        }
    }
}

/// Offene Verbindung zu einem Peer (Adresse, Strom)
type Conn = (String, Link);

/// Eine offene Verbindung zu jemandem, der Blobs abgibt.
enum Link {
    Tcp(TcpStream),
    /// zu einem Seeder, der nur über iroh zu erreichen ist (mesh.rs)
    Iroh(crate::mesh::Link),
}

impl Link {
    fn addr(&self) -> Option<String> {
        match self {
            Link::Tcp(s) => s.peer_addr().ok().map(|a| a.to_string()),
            Link::Iroh(l) => Some(l.addr()).filter(|a| !a.is_empty()),
        }
    }

    /// Nach einem Fehler einmal neu verbinden? Nur bei einem Seeder zu Hause, dem das Netz kurz weggebrochen ist.
    fn again(&self) -> bool {
        matches!(self, Link::Iroh(l) if l.again())
    }
}

/// Lässt bis zu 6 Peers gleichzeitig arbeiten: Der erste Treffer gewinnt, auf langsame oder tote wartet dann niemand mehr. Fällt
/// einer aus, rückt der nächste nach. Kommen über `more` weitere herein, bevor einer fertig ist, laufen sie mit. Sind dort alle Sender
/// fertig, kommt keiner mehr.
/// Zurück: das Ergebnis und wer bis dahin gescheitert ist.
fn race<T: Send + 'static>(
    peers: &[String],
    mut more: Option<&std::sync::mpsc::Receiver<Vec<String>>>,
    work: impl Fn(&str, &std::sync::atomic::AtomicBool) -> Result<T, String> + Send + Sync + 'static,
) -> Result<(T, Vec<String>), String> {
    use std::sync::mpsc::RecvTimeoutError::Disconnected;
    let shared = std::sync::Arc::new((work, std::sync::atomic::AtomicBool::new(false)));
    let (tx, rx) = std::sync::mpsc::channel::<(String, Result<T, String>)>();
    let mut queue: std::collections::VecDeque<String> = peers.iter().cloned().collect();
    let (mut open, mut last, mut failed) = (0usize, "keine peers".to_string(), Vec::new());
    loop {
        while open < 6 {
            let Some(peer) = queue.pop_front() else { break };
            open += 1;
            let (shared, tx) = (shared.clone(), tx.clone());
            crate::thr::spawn(move || {
                let r = (shared.0)(&peer, &shared.1);
                let _ = tx.send((peer, r));
            });
        }
        if open == 0 && more.is_none() {
            return Err(last);
        }
        match rx.recv_timeout(Duration::from_millis(if more.is_some() { 20 } else { 1000 })) {
            Ok((_, Ok(t))) => {
                shared.1.store(true, std::sync::atomic::Ordering::SeqCst);
                return Ok((t, failed));
            }
            Ok((peer, Err(e))) => {
                open -= 1;
                last = e;
                failed.push(peer);
            }
            Err(_) => {}
        }
        match more.map(|m| m.recv_timeout(Duration::ZERO)) {
            Some(Ok(l)) => queue.extend(l.into_iter().filter(|p| !peers.contains(p))),
            Some(Err(Disconnected)) => more = None,
            _ => {}
        }
    }
}

/// Feste Blob-Server (Host:Port), die zusätzlich zum DHT gefragt werden. Datei `fixed_peers.txt`
/// (eine Adresse pro Zeile, `#` = Kommentar); fehlt sie, gelten die beiden Server, mit denen der
/// alte lbrynet-Daemon RT-Videos geladen hat (gemessen, Port 5567).
pub fn fixed_peers() -> Vec<String> {
    let text = fs::read_to_string("fixed_peers.txt")
        .unwrap_or_else(|_| "51.210.0.109:5567\n51.81.57.64:5567\n".to_string());
    text.lines()
        .map(|l| l.split('#').next().unwrap_or("").trim().to_string())
        .filter(|l| !l.is_empty() && l.rsplit_once(':').map(|(_, p)| p.parse::<u16>().is_ok()).unwrap_or(false))
        .collect()
}

// Abbruch laufender Downloads: Gezählt wird, wie oft ein Stream gelöscht oder angehalten wurde. Ein Auftrag merkt sich den Stand zu Beginn.
// Ändert er sich, hört er beim nächsten Blob auf. Wer dasselbe Video gleich danach wieder öffnet, bekommt einen neuen Auftrag, den das nicht
// betrifft. Dazu, ob der Stream seitdem gelöscht ist.
static CANCELS: std::sync::Mutex<Option<std::collections::HashMap<String, (u64, bool)>>> = std::sync::Mutex::new(None);

fn cancel<R>(sd_hash: &str, f: impl FnOnce(&mut (u64, bool)) -> R) -> R {
    f(CANCELS.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Default::default).entry(sd_hash.to_string()).or_default())
}

pub fn cancel_stream(sd_hash: &str, deleted: bool) {
    cancel(sd_hash, |c| *c = (c.0 + 1, deleted));
}

fn cancels(sd_hash: &str) -> u64 {
    CANCELS.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|m| m.get(sd_hash)).map_or(0, |c| c.0)
}

/// Gelöscht und seitdem nicht neu bestellt?
fn gone_for_good(sd_hash: &str) -> bool {
    cancel(sd_hash, |c| c.1)
}

/// Der Auftrag endet vorzeitig. Kam nach dem Löschen noch die Beschreibung an, geht auch sie.
fn leave(sd_hash: &str) {
    if gone_for_good(sd_hash) && crate::shelf::remove(sd_hash).is_some() {
        crate::blobindex::removed(sd_hash);
        crate::streams::invalidate();
    }
}

/// Download-Auftrag aus der UI: Peers per DHT suchen, Stream laden, Zustand für die Anzeige melden.
pub fn download_job(tcp_port: u16, sd_hash: String) {
    use crate::stats::job_state;
    // Der Nutzer will diesen Stream selbst haben: er gehört nicht mehr dem Onramp-Zwischenspeicher (kein Ablauf).
    crate::onramp_cache::forget_stream(&sd_hash);
    let limit = crate::config::NodeConfig::limit_gb();
    let since = cancel(&sd_hash, |c| {
        c.1 = false;
        c.0
    });
    // Gelöscht oder angehalten, während geladen wurde: aufhören und den Zustand nicht mehr anfassen, er gehört vielleicht schon einem neuen Auftrag
    let gone = || cancels(&sd_hash) != since;
    // Sofort bei den festen Servern bestellen, die Suche im LBRY-Netz läuft nebenher.
    let fixed = fixed_peers();
    let found: std::sync::Arc<(std::sync::Mutex<(Vec<String>, u8)>, std::sync::Condvar)> = Default::default();
    let (tx, rx) = std::sync::mpsc::channel::<Vec<String>>();
    // Zwei Suchen zugleich: wer über TCP zu erreichen ist, und wer nur über iroh (mesh.rs)
    for search in [crate::dht::find_peers, crate::mesh::find] {
        found.0.lock().unwrap_or_else(|e| e.into_inner()).1 += 1;
        let (sd, found, tx) = (sd_hash.clone(), found.clone(), tx.clone());
        crate::thr::spawn(move || {
            let list = if crate::dht::wait_ready(Duration::from_secs(90)) { search(&sd) } else { Vec::new() };
            {
                let mut f = found.0.lock().unwrap_or_else(|e| e.into_inner());
                f.0.extend(list.clone());
                f.1 -= 1;
            }
            found.1.notify_all();
            let _ = tx.send(list);
        });
    }
    drop(tx);
    // Was die Suchen bis dahin gefunden haben (wartet höchstens `wait` auf beide)
    let others = |wait: Duration| -> Vec<String> {
        let g = found.0.lock().unwrap_or_else(|e| e.into_inner());
        let (g, _) = found.1.wait_timeout_while(g, wait, |f| f.1 > 0).unwrap_or_else(|e| e.into_inner());
        g.0.iter().filter(|p| !fixed.contains(p)).cloned().collect()
    };
    let net = Network::new(tcp_port, limit);
    let complete = |sd: &str| matches!(crate::streams::info(sd), Some(i) if i.complete());
    if !fixed.is_empty() {
        job_state(&sd_hash, &format!("{} feste Server, lade (DHT-Suche läuft nebenher)", fixed.len()), true);
        // Den SD-Blob holen die festen Server und die Anbieter aus dem LBRY-Netz um die Wette. Sind die festen weg oder haben sie
        // das Video nicht, geht es ohne Wartezeit bei den anderen weiter.
        let (mut first, mut conn) = (fixed.clone(), None);
        if !Network::have(&sd_hash) {
            if let Ok((c, failed)) = Network::fetch_race(limit, &fixed, Some(&rx), &sd_hash) {
                let p = c.0.clone();
                if !fixed.contains(&p) {
                    first = others(Duration::ZERO);
                    first.retain(|x| *x != p && !failed.contains(x));
                    first.insert(0, p);
                }
                conn = Some(c);
            }
        }
        if Network::have(&sd_hash) && !gone() {
            let _ = net.fetch_stream(&first, &sd_hash, conn, since);
        }
    }
    if gone() {
        return leave(&sd_hash);
    }
    if !complete(&sd_hash) {
        job_state(&sd_hash, "suche Peers", true);
        let mut peers = fixed.clone();
        peers.extend(others(Duration::from_secs(120)));
        if gone() {
            return leave(&sd_hash);
        }
        if peers.is_empty() {
            job_state(&sd_hash, "keine Peers gefunden", false);
            return;
        }
        job_state(&sd_hash, &format!("{} Peers gefunden, lade", peers.len()), true);
        if let Err(e) = net.fetch_stream(&peers, &sd_hash, None, since) {
            if gone() {
                return leave(&sd_hash);
            }
            if !complete(&sd_hash) {
                job_state(&sd_hash, &format!("Fehler: {e}"), false);
                return;
            }
        }
    }
    match crate::streams::info(&sd_hash) {
        Some(i) if i.complete() => {
            job_state(&sd_hash, "fertig", false);
            crate::dht::wake(); // neuer Host: sofort im DHT ankündigen
            crate::seedset::nudge(); // und der Brücke melden
        }
        Some(i) => job_state(&sd_hash, &format!("unvollständig: {} von {} Blobs", i.have, i.total), false),
        None => job_state(&sd_hash, "SD-Blob unlesbar", false),
    }
}

/// Einen einzelnen Blob neu holen (Bestandsprüfung). Fragt die festen Server, dann die Peers, die das Video oder den
/// Blob im DHT anbieten, höchstens 18 Peers. `sd` darf leer sein. `true`, wenn der Blob danach da ist.
pub fn refetch_blob(tcp_port: u16, sd: &str, hash: &str) -> bool {
    let limit = crate::config::NodeConfig::limit_gb();
    let net = Network::new(tcp_port, limit);
    let fixed = fixed_peers();
    if net.fetch_blob(&fixed, hash).is_ok() {
        return true;
    }
    if crate::anon::on() || !crate::dht::wait_ready(Duration::from_secs(30)) {
        return false;
    }
    let mut peers: Vec<String> = Vec::new();
    for key in [sd, hash] {
        if key.is_empty() || (key == hash && sd == hash && !peers.is_empty()) {
            continue;
        }
        for p in crate::dht::find_peers(key).into_iter().chain(if key == sd { crate::mesh::find(key) } else { Vec::new() }) {
            if !peers.contains(&p) && !fixed.contains(&p) {
                peers.push(p);
            }
        }
    }
    peers.truncate(18);
    peers.chunks(6).any(|c| net.fetch_blob(c, hash).is_ok())
}

static PLAYHEAD: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<String, usize>>> = std::sync::OnceLock::new();

/// Der Player meldet, bei welchem Blob (0-basiert) das Video gerade gebraucht wird (Start oder Sprung).
pub fn set_playhead(sd: &str, idx: usize) {
    if let Ok(mut m) = PLAYHEAD.get_or_init(Default::default).lock() {
        if m.len() > 2000 {
            m.clear(); // nur eine Notbremse: der Eintrag wird beim nächsten Sprung neu gesetzt
        }
        m.insert(sd.to_string(), idx);
    }
}

fn playhead_get(sd: &str) -> Option<usize> {
    PLAYHEAD.get_or_init(Default::default).lock().ok()?.get(sd).copied()
}

#[cfg(test)]
mod progress_tests {
    use super::*;
    use std::io::{Error, ErrorKind};

    /// Liefert `chunk` Byte je Aufruf, dazwischen `pause` Schlaf.
    struct Slow { left: usize, chunk: usize, pause: Duration }
    impl Read for Slow {
        fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
            std::thread::sleep(self.pause);
            let n = self.left.min(self.chunk).min(b.len());
            self.left -= n;
            for x in &mut b[..n] { *x = 7; }
            Ok(n)
        }
    }
    /// Immer Zeitüberschreitung, wie ein Peer, der nichts mehr sendet.
    struct Stuck;
    impl Read for Stuck {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            std::thread::sleep(Duration::from_millis(5));
            Err(Error::new(ErrorKind::WouldBlock, "t"))
        }
    }

    #[test]
    fn schneller_peer_wird_gelesen() {
        let mut r = Slow { left: 100_000, chunk: 10_000, pause: Duration::from_millis(0) };
        let mut buf = vec![0u8; 100_000];
        read_progress(&mut r, &mut buf, Duration::from_millis(200), 1000, Duration::from_secs(5)).unwrap();
        assert!(buf.iter().all(|x| *x == 7));
    }
    #[test]
    fn haengender_peer_bricht_nach_dem_fenster_ab() {
        let mut buf = vec![0u8; 1000];
        let t = std::time::Instant::now();
        let e = read_progress(&mut Stuck, &mut buf, Duration::from_millis(100), 100, Duration::from_secs(5)).unwrap_err();
        assert!(e.contains("zu langsam"), "{e}");
        assert!(t.elapsed() < Duration::from_secs(1));
    }
    #[test]
    fn troepfelnder_peer_bricht_ab() {
        // 1 Byte je 20 ms = 50 B/s, Fenster 100 ms verlangt 100 Byte
        let mut r = Slow { left: 10_000, chunk: 1, pause: Duration::from_millis(20) };
        let mut buf = vec![0u8; 10_000];
        let e = read_progress(&mut r, &mut buf, Duration::from_millis(100), 100, Duration::from_secs(5)).unwrap_err();
        assert!(e.contains("zu langsam"), "{e}");
    }
    #[test]
    fn langsamer_aber_stetiger_peer_wird_nicht_abgewuergt() {
        // 100 Byte je 10 ms = 10 KB/s, Fenster 100 ms verlangt 500 Byte
        let mut r = Slow { left: 5_000, chunk: 100, pause: Duration::from_millis(10) };
        let mut buf = vec![0u8; 5_000];
        read_progress(&mut r, &mut buf, Duration::from_millis(100), 500, Duration::from_secs(5)).unwrap();
    }
    #[test]
    fn gesamtfrist_gilt() {
        let mut r = Slow { left: 1_000_000, chunk: 1000, pause: Duration::from_millis(10) };
        let mut buf = vec![0u8; 1_000_000];
        let e = read_progress(&mut r, &mut buf, Duration::from_millis(50), 100, Duration::from_millis(200)).unwrap_err();
        assert!(e.contains("Gesamtfrist"), "{e}");
    }
    #[test]
    fn verbindung_beendet_ist_ein_fehler() {
        let mut r = Slow { left: 10, chunk: 10, pause: Duration::from_millis(0) };
        let mut buf = vec![0u8; 100];
        assert!(read_progress(&mut r, &mut buf, Duration::from_secs(1), 1, Duration::from_secs(5)).is_err());
    }
}

#[cfg(test)]
mod json_tests {
    use super::*;

    fn pair() -> (TcpStream, TcpStream) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let c = TcpStream::connect(l.local_addr().unwrap()).unwrap();
        let (s, _) = l.accept().unwrap();
        let _ = c.set_nodelay(true);
        (c, s)
    }

    #[test]
    fn blob_bytes_nach_dem_json_bleiben_liegen() {
        let (mut c, mut s) = pair();
        let data = b"}{\"kein json\"}}\n\0\xffrest";
        c.write_all(b" \n{\"incoming_blob\":{\"length\":3,\"x\":\"}\"}}").unwrap();
        c.write_all(data).unwrap();
        std::thread::sleep(Duration::from_millis(50));
        let v = Network::read_json(&mut s).unwrap();
        assert_eq!(v["incoming_blob"]["x"], "}");
        let mut got = vec![0u8; data.len()];
        s.read_exact(&mut got).unwrap();
        assert_eq!(got, data);
    }

    #[test]
    fn mehrere_anfragen_in_einem_paket() {
        let (mut c, mut s) = pair();
        c.write_all(b"{\"requested_blob\":\"a\"}{\"requested_blob\":\"b\"}\r\n{\"requested_blob\":\"c\"}").unwrap();
        for want in ["a", "b", "c"] {
            assert_eq!(Network::read_json(&mut s).unwrap()["requested_blob"], want);
        }
        drop(c);
        assert_eq!(Network::read_json(&mut s).unwrap_err(), "peer weg");
    }

    #[test]
    fn anfrage_in_kleinen_stuecken_und_lange_anfrage() {
        let (mut c, mut s) = pair();
        let t = std::thread::spawn(move || {
            for b in b"{\"requested_blobs\":[\"ab\",\"cd\"]}" {
                c.write_all(&[*b]).unwrap();
                std::thread::sleep(Duration::from_millis(1));
            }
            // länger als ein Blick in den Puffer
            let many: Vec<String> = (0..300).map(|i| format!("{i:096x}")).collect();
            c.write_all(serde_json::json!({ "requested_blobs": many }).to_string().as_bytes()).unwrap();
            c
        });
        assert_eq!(Network::read_json(&mut s).unwrap()["requested_blobs"][1], "cd");
        assert_eq!(Network::read_json(&mut s).unwrap()["requested_blobs"].as_array().unwrap().len(), 300);
        drop(t.join().unwrap());
    }

    #[test]
    fn abgebrochene_und_zu_grosse_anfrage() {
        let (mut c, mut s) = pair();
        c.write_all(b"{\"requested_blob\":\"a").unwrap();
        drop(c);
        assert_eq!(Network::read_json(&mut s).unwrap_err(), "peer weg");
        let (mut c, mut s) = pair();
        let t = std::thread::spawn(move || {
            let _ = c.write_all(&vec![b'x'; MAX_JSON + 5000]);
            c
        });
        assert_eq!(Network::read_json(&mut s).unwrap_err(), "json zu gross");
        drop(s);
        drop(t.join());
    }

    #[test]
    fn nur_blob_namen_werden_nachgesehen() {
        // zeigt auf eine Datei, die es gibt (Cargo.toml im Arbeitsordner der Tests), ist aber kein Blob-Name
        let trick = format!("{}Cargo.toml", "./".repeat(20) + "../");
        for n in ["Cargo.toml", trick.as_str(), "", "..", &"/".repeat(96), &"A".repeat(96)] {
            assert!(!Network::have(n), "{n}");
            assert!(Network::local_blob(n).is_none(), "{n}");
        }
    }

    #[test]
    fn platz_wird_immer_wieder_frei() {
        let before = active_sessions();
        let ip = "203.0.113.77".to_string();
        with_usage(&ip, |e| e.2 += 1);
        ACTIVE_SESSIONS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let slot = Slot(ip.clone());
        // auch wenn der Thread der Verbindung abstürzt
        let r = std::thread::spawn(move || {
            let _slot = slot;
            panic!("Absicht, gehört zum Test");
        })
        .join();
        assert!(r.is_err());
        assert_eq!(with_usage(&ip, |e| e.2), 0);
        assert!(active_sessions() <= before);
    }
}

#[cfg(test)]
mod race_tests {
    use super::*;
    use std::time::Instant;

    /// „gut“ liefert, „tot“ hängt lange, alles andere scheitert sofort.
    fn work(peer: &str, _: &std::sync::atomic::AtomicBool) -> Result<String, String> {
        match &peer[..3] {
            "gut" => Ok(peer.to_string()),
            "tot" => {
                std::thread::sleep(Duration::from_secs(3));
                Err("keine Antwort".into())
            }
            _ => Err(format!("{peer}: nicht da")),
        }
    }
    fn list(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn auf_tote_wartet_niemand() {
        let t = Instant::now();
        let (p, failed) = race(&list(&["tot1", "weg1", "gut1", "tot2"]), None, work).unwrap();
        assert!(p == "gut1" && t.elapsed() < Duration::from_secs(1), "{p} {:?}", t.elapsed());
        assert!(failed.is_empty() || failed == ["weg1"]);
    }

    #[test]
    fn wer_ausfaellt_wird_ersetzt() {
        let mut v: Vec<String> = (0..14).map(|i| format!("weg{i}")).collect();
        v.push("gut".into());
        assert_eq!(race(&v, None, work).unwrap().0, "gut");
        v.pop();
        assert!(race(&v, None, work).unwrap_err().contains("nicht da"));
        assert_eq!(race(&[], None, work).unwrap_err(), "keine peers");
    }

    /// Feste Server tot, die Suche liefert kurz darauf einen Anbieter: Der bekommt sofort den Auftrag.
    #[test]
    fn spaeter_gefundene_laufen_mit() {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(150));
            let _ = tx.send(list(&["tot1", "gut2"]));
        });
        let t = Instant::now();
        assert_eq!(race(&list(&["tot1", "tot2"]), Some(&rx), work).unwrap().0, "gut2");
        assert!(t.elapsed() < Duration::from_secs(1), "{:?}", t.elapsed());
        // Findet die Suche nichts, endet es mit den festen
        let (tx, rx) = std::sync::mpsc::channel();
        drop(tx);
        assert!(race(&list(&["weg1"]), Some(&rx), work).is_err());
    }
}

#[cfg(test)]
mod gate_tests {
    use super::*;
    use std::sync::atomic::Ordering::Relaxed;
    use std::time::Instant;

    /// Lässt das erste Stück mit `rate(Sekunde, zweite läuft)` Bytes je Sekunde laufen und meldet, wann die drei Wartenden los dürfen
    /// (Sekunden) und ob sie es zusätzlich holen sollen. Der erste Wartende gehört zu demselben Peer.
    fn play(rate: impl Fn(f64, bool) -> f64) -> Vec<(f64, bool)> {
        let gate = Gate::default();
        assert!(gate.lead("a") && !gate.lead("b"));
        gate.begin("erstes");
        let t = Instant::now();
        let mut out = std::thread::scope(|s| {
            let hs: Vec<_> = ["a", "b", "c"]
                .iter()
                .map(|p| {
                    std::thread::sleep(Duration::from_millis(5));
                    s.spawn(|| (gate.wait(p).is_some(), t.elapsed().as_secs_f64()))
                })
                .collect();
            let mut got = 0.0;
            while got < MAX_BLOB as f64 && t.elapsed() < Duration::from_secs(7) {
                std::thread::sleep(Duration::from_millis(10));
                let second = gate.lock().second.is_some();
                got += rate(t.elapsed().as_secs_f64(), second) * 0.01;
                gate.got.store(got as u64, Relaxed);
            }
            gate.open();
            hs.into_iter().map(|h| h.join().unwrap()).map(|(x, s)| (s, x)).collect::<Vec<_>>()
        });
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        out
    }

    #[test]
    fn schnelle_leitung_erst_das_erste_stueck() {
        let v = play(|_, _| 8e6); // 2 MB in 0,26 s
        assert!(v.iter().all(|x| x.0 > 0.2 && x.0 < 0.9 && !x.1), "{v:?}");
    }

    #[test]
    fn keine_antwort_dann_holt_es_ein_anderer() {
        let v = play(|_, _| 0.0);
        assert!(v.iter().all(|x| x.0 > 1.4 && x.0 < 2.2), "{v:?}");
        assert_eq!(v.iter().filter(|x| x.1).count(), 1, "{v:?}");
    }

    /// Langsamer Peer an schneller Leitung: Die zweite Verbindung stört nicht, also dürfen alle, und das Stück kommt zusätzlich woanders her.
    #[test]
    fn langsamer_peer() {
        let v = play(|_, _| 200e3);
        assert!(v[0].0 > 0.95 && v[0].0 < 1.6 && v[2].0 > 1.6 && v[2].0 < 2.6, "{v:?}");
        assert_eq!(v.iter().filter(|x| x.1).count(), 1, "{v:?}");
    }

    /// Langsame Leitung: Die zweite Verbindung nimmt der ersten die Hälfte weg, die übrigen warten weiter.
    #[test]
    fn langsame_leitung() {
        let v = play(|_, second| if second { 300e3 } else { 700e3 });
        assert!(v[0].0 < 1.6 && v[1].0 > 4.0 && v[2].0 > 4.0, "{v:?}");
        assert!(v.iter().all(|x| !x.1), "{v:?}");
    }

    /// Alle Arbeiter an einem iroh-Seeder teilen sich eine Verbindung. Ein anderer Peer darf dasselbe Stück nach einer Weile auch holen.
    #[test]
    fn dieselbe_leitung_bekommt_kein_stueck_zweimal() {
        let (home, far) = (format!("iroh:{}", "a".repeat(64)), "1.2.3.4:4444");
        let h = "e".repeat(96);
        let piece = |by: &str, ago: Duration| std::sync::Mutex::new([(h.clone(), Flight { since: Instant::now() - ago, by: vec![by.to_string()] })].into());
        let pick = |f: &_, who: &str| Network::endgame_pick(std::slice::from_ref(&h), f, who);
        let f = piece(&home, ENDGAME_WAIT);
        assert_eq!(pick(&f, &home), Err(true), "warten statt noch einmal bestellen");
        assert_eq!(pick(&f, far), Ok(h.clone()));
        assert_eq!(pick(&f, far), Err(true), "eben erst bestellt");
        let f = piece(far, ENDGAME_WAIT);
        assert_eq!(pick(&f, far), Ok(h.clone()), "über TCP hilft eine zweite Verbindung, wenn die erste hängt");
        assert_eq!(pick(&piece(far, Duration::ZERO), &home), Err(true));
        assert_eq!(pick(&std::sync::Mutex::new(Default::default()), &home), Err(false));
    }
}
