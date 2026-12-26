//! Windows-Firewall: Kommt jemand von außen zu diesem Programm durch? Und auf Knopfdruck die Freigabe dafür.
//!
//! Ohne Regel lässt Windows niemanden herein. Beim ersten Start fragt es selbst nach. Wer dort auf „Abbrechen“ tippt, bekommt eine Sperre, und die
//! ist stärker als jede Freigabe. Auch „Zulassen“ hilft nicht immer: Es gilt oft nur für private Netze, und Windows führt viele WLANs als öffentlich.
//!
//!  * Lesen darf jeder. Es zählen die Netzprofile, die gerade gelten.
//!  * Ändern darf nur ein Administrator. Dafür startet sich das Programm noch einmal mit `--firewall open` oder `close`. Windows fragt nach,
//!    dieser zweite Start ändert die Regeln und endet, ohne den Node zu starten.
//!  * Die Freigabe gilt für genau diese Programmdatei, für TCP und UDP und in allen Netzprofilen. Die Sperren für dieselbe Datei verschwinden dabei.
//!    Regeln anderer Programme und Regeln, die nur für bestimmte Gegenstellen gelten, bleiben, wie sie sind.
//!  * Ob der Node danach erreichbar ist, sagt die Rückruf-Probe: Der Router (portmap.rs) muss auch offen sein.
//!
//! Von Hand: `lbry-oxide --firewall` zeigt den Zustand, `--firewall open` und `--firewall close` ändern ihn.

#![cfg_attr(not(windows), allow(dead_code))]

use std::sync::Mutex;
use std::time::Instant;

const TCP: i32 = 6;
const UDP: i32 = 17;
const ANY: i32 = 256;

/// Eine eingeschaltete Regel für ankommende Verbindungen, soweit sie hier zählt.
#[derive(Clone, Debug, Default)]
struct Rule {
    name: String,
    /// Programmdatei, leer = gilt für jedes Programm
    app: String,
    allow: bool,
    proto: i32,
    /// leer oder „*“ = alle, sonst wie „80,5000-5010“
    ports: String,
    /// Netzprofile als Bits: 1 Domäne, 2 privat, 4 öffentlich
    profiles: i32,
    /// Gilt nur für bestimmte Gegenstellen, einen Dienst oder eine Store-App und sagt deshalb nichts über uns
    narrow: bool,
}

impl Rule {
    /// Freigabe ohne Programm und ohne Port. Sie sieht aus wie „alles offen“, gilt aber meist nur für etwas, das diese Schnittstelle nicht verrät,
    /// zum Beispiel für das Netz eines Containers. Im Zweifel gilt die Firewall als zu.
    fn vague(&self) -> bool {
        self.allow && self.app.is_empty() && matches!(self.ports.trim(), "" | "*")
    }

    fn fits(&self, exe: &str, (proto, port): (i32, u16), profile: i32) -> bool {
        !self.narrow
            && !self.vague()
            && (self.app.is_empty() || same(&self.app, exe))
            && (self.proto == proto || self.proto == ANY)
            && has_port(&self.ports, port)
            && self.profiles & profile != 0
    }

    /// Freigabe für die ganze Programmdatei, wie `open` sie anlegt.
    fn is_full(&self, exe: &str, proto: i32) -> bool {
        self.allow && !self.narrow && same(&self.app, exe) && (self.proto == proto || self.proto == ANY) && matches!(self.ports.as_str(), "" | "*") && self.profiles & 7 == 7
    }
}

/// Ein Netzprofil, das gerade gilt.
#[derive(Clone, Copy, Debug)]
struct Profile {
    bit: i32,
    on: bool,
    /// „Alle eingehenden Verbindungen blockieren“, auch die freigegebenen
    locked: bool,
    /// Die Grundeinstellung lässt alles herein
    free: bool,
}

/// Von gut nach schlecht: Gelten mehrere Netzprofile, zählt das schlechteste.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum State {
    Off,
    Open,
    Closed,
    Blocked,
    Locked,
}

impl State {
    fn word(self) -> &'static str {
        match self {
            State::Off => "off",
            State::Open => "open",
            State::Closed => "closed",
            State::Blocked => "blocked",
            State::Locked => "locked",
        }
    }
}

fn same(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

fn has_port(list: &str, port: u16) -> bool {
    matches!(list.trim(), "" | "*")
        || list.split(',').any(|x| {
            let (a, b) = x.split_once('-').unwrap_or((x, x));
            matches!((a.trim().parse::<u16>(), b.trim().parse::<u16>()), (Ok(a), Ok(b)) if (a..=b).contains(&port))
        })
}

fn judge(exe: &str, needs: &[(i32, u16)], profiles: &[Profile], rules: &[Rule]) -> State {
    let one = |p: &Profile| {
        let hit = |allow: bool, n: &(i32, u16)| rules.iter().any(|r| r.allow == allow && r.fits(exe, *n, p.bit));
        if !p.on {
            State::Off
        } else if p.locked {
            State::Locked
        } else if needs.iter().any(|n| hit(false, n)) {
            State::Blocked
        } else if p.free || needs.iter().all(|n| hit(true, n)) {
            State::Open
        } else {
            State::Closed
        }
    };
    profiles.iter().map(one).max().unwrap_or(State::Off)
}

/// Name der Regel für alle Programme, die den Ausschlag gibt. Leer, wenn es keine gibt. Der Schalter ändert sie nicht.
fn foreign<'a>(state: State, needs: &[(i32, u16)], profiles: &[Profile], rules: &'a [Rule]) -> &'a str {
    let allow = match state {
        State::Open => true,
        State::Blocked => false,
        _ => return "",
    };
    let hit = |r: &&Rule| r.app.is_empty() && r.allow == allow && profiles.iter().any(|p| p.on && needs.iter().any(|n| r.fits("", *n, p.bit)));
    rules.iter().find(hit).map_or("", |r| &r.name)
}

/// Pfad ohne den Vorsatz, den Windows aufgelösten Pfaden gibt.
fn plain(p: &str) -> String {
    match p.strip_prefix(r"\\?\UNC\") {
        Some(r) => format!(r"\\{r}"),
        None => p.strip_prefix(r"\\?\").unwrap_or(p).to_string(),
    }
}

/// `%NAME%` in einem Pfad ersetzen. Unbekanntes bleibt stehen.
fn expand(p: &str, var: impl Fn(&str) -> Option<String>) -> String {
    let (mut out, mut rest) = (String::new(), p);
    while let Some(a) = rest.find('%') {
        let Some(n) = rest[a + 1..].find('%') else { break };
        let name = &rest[a + 1..a + 1 + n];
        out.push_str(&rest[..a]);
        out.push_str(&var(name).unwrap_or_else(|| format!("%{name}%")));
        rest = &rest[a + n + 2..];
    }
    out + rest
}

#[derive(Clone, Default)]
struct View {
    state: Option<State>,
    /// Es gibt eine Freigabe für diese Programmdatei, die der Schalter zurücknehmen kann
    mine: bool,
    /// siehe `foreign`
    by: String,
    at: Option<Instant>,
    reading: bool,
    busy: bool,
    /// "" | denied | failed | other
    msg: &'static str,
    code: u32,
}

static VIEW: Mutex<View> = Mutex::new(View { state: None, mine: false, by: String::new(), at: None, reading: false, busy: false, msg: "", code: 0 });

fn view() -> std::sync::MutexGuard<'static, View> {
    VIEW.lock().unwrap_or_else(|e| e.into_inner())
}

/// Zustand für Diagnose und Oberfläche. `None`: kein Windows oder noch nicht gelesen.
pub fn word() -> Option<&'static str> {
    view().state.map(State::word)
}

#[cfg(not(windows))]
pub use other::*;
#[cfg(not(windows))]
mod other {
    pub fn start(_port: u16) {}

    pub fn json() -> String {
        "{\"ok\":true,\"os\":\"other\"}".into()
    }

    pub fn change(_open: bool) -> String {
        crate::hub::error_json("Die Freigabe gibt es nur unter Windows.")
    }

    pub fn cli(args: &[String]) -> Option<i32> {
        (args.get(1).map(String::as_str) == Some("--firewall")).then(|| {
            eprintln!("--firewall gibt es nur unter Windows.");
            2
        })
    }
}

#[cfg(windows)]
pub use win::{change, cli, json, start};
#[cfg(windows)]
mod win {
    use super::*;
    use std::sync::atomic::{AtomicU16, Ordering};
    use std::time::Duration;
    use windows::core::{w, Interface, Result, BSTR, HRESULT, HSTRING, PCWSTR};
    use windows::Win32::Foundation::{CloseHandle, ERROR_CANCELLED, E_ACCESSDENIED, VARIANT_TRUE};
    use windows::Win32::NetworkManagement::WindowsFirewall::*;
    use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoUninitialize, IDispatch, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED};
    use windows::Win32::System::Ole::IEnumVARIANT;
    use windows::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject};
    use windows::Win32::System::Variant::{VARIANT, VT_EMPTY};
    use windows::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, SW_HIDE};

    const NAME: &str = "LBRY Oxide";
    /// So lange gilt ein gelesener Zustand, solange die Oberfläche zusieht.
    const FRESH: Duration = Duration::from_secs(20);
    /// So antwortet Windows, wenn der Firewall-Dienst nicht läuft.
    const NO_SERVICE: HRESULT = HRESULT(0x8007_06D9_u32 as i32);

    static PORT: AtomicU16 = AtomicU16::new(5555);

    /// COM ist je Thread angemeldet. Als Erstes anlegen, dann geht es als Letztes.
    struct Com;

    impl Com {
        fn new() -> Result<Com> {
            unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()? };
            Ok(Com)
        }
    }

    impl Drop for Com {
        fn drop(&mut self) {
            unsafe { CoUninitialize() }
        }
    }

    fn exe() -> String {
        let p = std::env::current_exe().unwrap_or_default();
        plain(&std::fs::canonicalize(&p).unwrap_or(p).to_string_lossy())
    }

    fn needs() -> [(i32, u16); 2] {
        [(TCP, PORT.load(Ordering::Relaxed)), (UDP, crate::dht::udp_port())]
    }

    fn text(r: Result<BSTR>) -> String {
        r.unwrap_or_default().to_string()
    }

    /// Programmdatei einer Regel. Dieselbe Datei kann unter mehreren Pfaden stehen (Kurznamen, Verknüpfungen von Ordnern).
    fn app(r: &INetFwRule, exe: &str) -> String {
        let a = expand(&text(unsafe { r.ApplicationName() }), |n| std::env::var(n).ok());
        let name = |p: &str| p.rsplit('\\').next().unwrap_or("").to_lowercase();
        if !a.is_empty() && !same(&a, exe) && name(&a) == name(exe) {
            return std::fs::canonicalize(&a).map(|p| plain(&p.to_string_lossy())).unwrap_or(a);
        }
        a
    }

    /// Nur eingeschaltete Regeln für ankommende Verbindungen.
    fn read(r: &INetFwRule, exe: &str) -> Option<Rule> {
        unsafe {
            if r.Direction().ok()? != NET_FW_RULE_DIR_IN || !r.Enabled().ok()?.as_bool() {
                return None;
            }
            let app = app(r, exe);
            let part = |x: Result<BSTR>| !matches!(text(x).as_str(), "" | "*");
            let named = |x: Result<BSTR>| !text(x).is_empty();
            let mut narrow = named(r.ServiceName())
                || part(r.RemoteAddresses())
                || part(r.LocalAddresses())
                || part(r.RemotePorts())
                || !matches!(text(r.InterfaceTypes()).as_str(), "" | "All")
                || r.Interfaces().is_ok_and(|v| v.vt() != VT_EMPTY);
            if let Ok(x) = r.cast::<INetFwRule3>() {
                // Regeln der Store-Apps nennen keine Datei und sähen sonst aus wie eine Freigabe für alle
                narrow |= named(x.LocalAppPackageId())
                    || app.is_empty() && named(x.LocalUserOwner())
                    || named(x.LocalUserAuthorizedList())
                    || named(x.RemoteUserAuthorizedList())
                    || named(x.RemoteMachineAuthorizedList())
                    || x.SecureFlags().unwrap_or(0) != 0;
            }
            Some(Rule { name: text(r.Name()), app, allow: r.Action().ok()? == NET_FW_ACTION_ALLOW, proto: r.Protocol().ok()?, ports: text(r.LocalPorts()), profiles: r.Profiles().ok()?, narrow })
        }
    }

    fn all(p: &INetFwPolicy2) -> Result<Vec<INetFwRule>> {
        let e: IEnumVARIANT = unsafe { p.Rules()?._NewEnum()? }.cast()?;
        let mut out = Vec::new();
        loop {
            let (mut v, mut n) = ([VARIANT::default()], 0u32);
            unsafe { e.Next(&mut v, &mut n) }.ok()?;
            if n == 0 {
                return Ok(out);
            }
            out.extend(IDispatch::try_from(&v[0]).and_then(|d| d.cast()));
        }
    }

    fn policy() -> Result<INetFwPolicy2> {
        unsafe { CoCreateInstance(&NetFwPolicy2, None, CLSCTX_INPROC_SERVER) }
    }

    fn profiles(p: &INetFwPolicy2) -> Result<Vec<Profile>> {
        unsafe {
            let now = p.CurrentProfileTypes()? & 7;
            let now = if now == 0 { NET_FW_PROFILE2_PUBLIC.0 } else { now };
            let mut out = Vec::new();
            for bit in [1, 2, 4].into_iter().filter(|b| now & b != 0) {
                let t = NET_FW_PROFILE_TYPE2(bit);
                out.push(Profile {
                    bit,
                    on: p.get_FirewallEnabled(t)?.as_bool(),
                    locked: p.get_BlockAllInboundTraffic(t)?.as_bool(),
                    free: p.get_DefaultInboundAction(t)? == NET_FW_ACTION_ALLOW,
                });
            }
            Ok(out)
        }
    }

    struct Look {
        state: State,
        mine: bool,
        by: String,
        profiles: Vec<Profile>,
    }

    fn look() -> Result<Look> {
        let _com = Com::new()?;
        let (p, exe, needs) = (policy()?, exe(), needs());
        let rules: Vec<Rule> = all(&p)?.iter().filter_map(|r| read(r, &exe)).collect();
        let mine = rules.iter().any(|r| r.allow && !r.narrow && same(&r.app, &exe));
        let profiles = profiles(&p)?;
        let state = judge(&exe, &needs, &profiles, &rules);
        Ok(Look { state, mine, by: foreign(state, &needs, &profiles, &rules).to_string(), profiles })
    }

    /// Regeln ändern. Braucht Administratorrechte, sonst kommt `E_ACCESSDENIED` und nichts ist geändert.
    fn write(open: bool) -> Result<()> {
        let _com = Com::new()?;
        let (p, exe) = (policy()?, exe());
        let list = unsafe { p.Rules()? };
        let mut have = Vec::new();
        for r in all(&p)? {
            let Some(x) = read(&r, &exe).filter(|x| same(&x.app, &exe) && !x.narrow) else { continue };
            if x.allow == open {
                have.push(x);
                continue;
            }
            // Beim Öffnen gehen die Sperren, beim Schließen die Freigaben. Windows löscht nach dem Namen, den auch fremde Regeln
            // tragen können, deshalb bekommt die Regel vorher einen eigenen.
            let name = BSTR::from(format!("{NAME} {:016x}", rand::random::<u64>()));
            unsafe {
                r.SetName(&name)?;
                list.Remove(&name)?;
            }
        }
        for proto in [TCP, UDP] {
            if !open || have.iter().any(|x| x.is_full(&exe, proto)) {
                continue;
            }
            unsafe {
                let r: INetFwRule = CoCreateInstance(&NetFwRule, None, CLSCTX_INPROC_SERVER)?;
                r.SetName(&NAME.into())?;
                r.SetDescription(&"Lets other LBRY nodes reach this program. Switch it off in the app: Network, Ways.".into())?;
                r.SetApplicationName(&exe.as_str().into())?;
                r.SetProtocol(proto)?;
                r.SetDirection(NET_FW_RULE_DIR_IN)?;
                r.SetProfiles(NET_FW_PROFILE2_ALL.0)?;
                r.SetAction(NET_FW_ACTION_ALLOW)?;
                r.SetEnabled(VARIANT_TRUE)?;
                list.Add(&r)?;
            }
        }
        Ok(())
    }

    /// Dasselbe Programm mit Administratorrechten starten. Hier fragt Windows nach.
    fn raise(open: bool) -> std::result::Result<(), u32> {
        let run = || -> Result<u32> {
            let _com = Com::new()?;
            let file = HSTRING::from(exe());
            let args = HSTRING::from(format!("--firewall {} raised", if open { "open" } else { "close" }));
            unsafe {
                let mut i = SHELLEXECUTEINFOW {
                    cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
                    fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
                    hwnd: GetForegroundWindow(), // sonst blinkt die Frage nur in der Taskleiste
                    lpVerb: w!("runas"),
                    lpFile: PCWSTR(file.as_ptr()),
                    lpParameters: PCWSTR(args.as_ptr()),
                    nShow: SW_HIDE.0,
                    ..Default::default()
                };
                ShellExecuteExW(&mut i)?;
                WaitForSingleObject(i.hProcess, 60_000);
                let mut code = 0;
                let r = GetExitCodeProcess(i.hProcess, &mut code);
                let _ = CloseHandle(i.hProcess);
                r.map(|_| code)
            }
        };
        match run() {
            Ok(0) => Ok(()),
            Ok(c) => Err(c),
            Err(e) => Err(e.code().0 as u32),
        }
    }

    fn set(open: bool, may_raise: bool) -> std::result::Result<(), u32> {
        match write(open) {
            Ok(()) => Ok(()),
            Err(e) if e.code() == E_ACCESSDENIED && may_raise => raise(open),
            Err(e) => Err(e.code().0 as u32),
        }
    }

    fn refresh() -> Option<State> {
        let r = look();
        let mut v = view();
        v.reading = false;
        v.at = Some(Instant::now());
        match r {
            Ok(l) => (v.state, v.mine, v.by) = (Some(l.state), l.mine, l.by),
            Err(e) if e.code() == NO_SERVICE => (v.state, v.mine) = (Some(State::Off), false),
            Err(e) => {
                log::warn!("Windows-Firewall: nicht lesbar: {e}");
                v.state = None;
            }
        }
        v.state
    }

    pub fn start(port: u16) {
        PORT.store(port, Ordering::Relaxed);
        crate::thr::spawn(refresh);
    }

    pub fn json() -> String {
        let mut v = view();
        if !v.reading && !v.busy && v.at.is_none_or(|t| t.elapsed() > FRESH) {
            v.reading = true;
            crate::thr::spawn(refresh);
        }
        format!(
            "{{\"ok\":true,\"os\":\"windows\",\"state\":\"{}\",\"mine\":{},\"by\":{},\"busy\":{},\"msg\":\"{}\",\"code\":\"0x{:08X}\"}}",
            v.state.map_or("unknown", State::word),
            v.mine,
            crate::stats::json_str(&v.by),
            v.busy,
            v.msg,
            v.code
        )
    }

    /// Öffnen oder schließen. Kommt sofort zurück, denn Windows wartet auf den Menschen davor.
    pub fn change(open: bool) -> String {
        {
            let mut v = view();
            if v.busy {
                return crate::hub::error_json("Windows wartet noch auf deine Antwort.");
            }
            (v.busy, v.msg, v.code) = (true, "", 0);
        }
        crate::thr::spawn(move || {
            let r = set(open, true);
            let now = refresh();
            {
                let mut v = view();
                v.busy = false;
                (v.msg, v.code) = match r {
                    Err(c) if c == ERROR_CANCELLED.to_hresult().0 as u32 => ("denied", c),
                    Err(c) => ("failed", c),
                    Ok(()) if open && now == Some(State::Blocked) => ("other", 0),
                    Ok(()) => ("", 0),
                };
                log::info!("Windows-Firewall: {} angefordert, Zustand {}, Ergebnis {:?}", if open { "Freigabe" } else { "Ende der Freigabe" }, now.map_or("?", State::word), r);
            }
            if r.is_ok() {
                // Ohne Freigabe erreichen den Node oft auch die Antworten des Routers nicht: Portfreigabe und Prüfung gleich wiederholen
                crate::portmap::again();
                crate::selfcheck::trigger();
            }
        });
        json()
    }

    /// `--firewall [open|close]`: läuft vor allem anderen und startet keinen Node. `raised` heißt: schon mit Administratorrechten.
    pub fn cli(args: &[String]) -> Option<i32> {
        if args.get(1).map(String::as_str) != Some("--firewall") {
            return None;
        }
        let r = match args.get(2).map(String::as_str) {
            Some("open") => set(true, args.len() < 4),
            Some("close") => set(false, args.len() < 4),
            _ => Ok(()),
        };
        if args.len() < 4 {
            match look() {
                Ok(l) => {
                    println!("Windows-Firewall: {} (eigene Freigabe: {})", l.state.word(), if l.mine { "ja" } else { "nein" });
                    println!("Netzprofile (1 Domäne, 2 privat, 4 öffentlich): {}", l.profiles.iter().map(|p| format!("{} {}", p.bit, if p.on { "an" } else { "aus" })).collect::<Vec<_>>().join(", "));
                    if !l.by.is_empty() {
                        println!("Regel für alle Programme: {}", l.by);
                    }
                }
                Err(e) => println!("Windows-Firewall: nicht lesbar: {e}"),
            }
        }
        Some(r.err().unwrap_or(0) as i32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXE: &str = r"C:\Users\Jörg\AppData\Local\LBRY Oxide\lbry-app.exe";
    const NEEDS: [(i32, u16); 2] = [(TCP, 5555), (UDP, 5557)];
    const PUBLIC: Profile = Profile { bit: 4, on: true, locked: false, free: false };

    fn rule(app: &str, allow: bool, proto: i32, profiles: i32) -> Rule {
        Rule { name: "x".into(), app: app.into(), allow, proto, ports: String::new(), profiles, narrow: false }
    }

    fn see(p: &[Profile], r: &[Rule]) -> State {
        judge(EXE, &NEEDS, p, r)
    }

    #[test]
    fn ohne_regel_ist_zu_und_die_freigabe_oeffnet() {
        assert_eq!(see(&[PUBLIC], &[]), State::Closed);
        // Windows schreibt Pfade gern klein
        let ours = [rule(&EXE.to_lowercase(), true, TCP, i32::MAX), rule(EXE, true, UDP, i32::MAX)];
        assert_eq!(see(&[PUBLIC], &ours), State::Open);
        assert_eq!(see(&[PUBLIC], &ours[..1]), State::Closed, "UDP fehlt noch");
        assert!(ours[0].is_full(EXE, TCP) && !ours[0].is_full(EXE, UDP));
        // Ein anderes Programm mit gleichem Dateinamen zählt nicht
        assert_eq!(see(&[PUBLIC], &[rule(r"D:\alt\lbry-app.exe", true, ANY, i32::MAX)]), State::Closed);
    }

    #[test]
    fn eine_sperre_ist_staerker_als_jede_freigabe() {
        let r = [rule(EXE, true, ANY, i32::MAX), rule(EXE, false, TCP, 4)];
        assert_eq!(see(&[PUBLIC], &r), State::Blocked);
        // Im privaten Netz gilt dieselbe Sperre nicht
        assert_eq!(see(&[Profile { bit: 2, ..PUBLIC }], &r), State::Open);
        // Zwei Netze zugleich, zum Beispiel WLAN und VPN: Das schlechtere zählt
        assert_eq!(see(&[Profile { bit: 2, ..PUBLIC }, PUBLIC], &r), State::Blocked);
    }

    #[test]
    fn zulassen_nur_fuer_private_netze_reicht_im_oeffentlichen_nicht() {
        let r = [rule(EXE, true, TCP, 2), rule(EXE, true, UDP, 2)];
        assert_eq!(see(&[Profile { bit: 2, ..PUBLIC }], &r), State::Open);
        assert_eq!(see(&[PUBLIC], &r), State::Closed);
        assert!(!r[0].is_full(EXE, TCP), "die volle Freigabe kommt noch dazu");
    }

    #[test]
    fn enge_regeln_zaehlen_nicht() {
        // Regeln von Store-Apps nennen keine Datei, gelten aber nicht für uns
        let shop = Rule { narrow: true, ..rule("", true, ANY, i32::MAX) };
        assert_eq!(see(&[PUBLIC], &[shop]), State::Closed);
        // Docker legt für das Netz eines Containers eine Regel ohne Programm und ohne Port an
        assert_eq!(see(&[PUBLIC], &[rule("", true, ANY, i32::MAX)]), State::Closed);
        assert_eq!(see(&[PUBLIC], &[rule("", false, ANY, i32::MAX), rule(EXE, true, ANY, i32::MAX)]), State::Blocked, "eine Sperre für alle gilt auch für uns");
        let net = Rule { narrow: true, ..rule(EXE, false, ANY, i32::MAX) };
        assert_eq!(see(&[PUBLIC], &[net, rule(EXE, true, ANY, i32::MAX)]), State::Open);
    }

    #[test]
    fn grundeinstellungen_von_windows() {
        let ours = [rule(EXE, true, ANY, i32::MAX)];
        assert_eq!(see(&[Profile { on: false, ..PUBLIC }], &[]), State::Off);
        assert_eq!(see(&[Profile { locked: true, ..PUBLIC }], &ours), State::Locked);
        assert_eq!(see(&[Profile { free: true, ..PUBLIC }], &[]), State::Open);
        assert_eq!(see(&[Profile { on: false, ..PUBLIC }, Profile { bit: 2, ..PUBLIC }], &[]), State::Closed);
    }

    #[test]
    fn offene_ports_fuer_alle_programme() {
        let p = |ports: &str, proto| Rule { ports: ports.into(), ..rule("", true, proto, 7) };
        assert_eq!(see(&[PUBLIC], &[p("80,5550-5560", TCP), p("5557", UDP)]), State::Open);
        // Die Oberfläche nennt die Regel, denn der Schalter kann sie nicht ändern
        assert_eq!(foreign(State::Open, &NEEDS, &[PUBLIC], &[p("80", TCP), Rule { name: "Spiel".into(), ..p("5557", UDP) }]), "Spiel");
        assert_eq!(foreign(State::Open, &NEEDS, &[PUBLIC], &[rule(EXE, true, ANY, 7)]), "");
        assert_eq!(see(&[PUBLIC], &[p("80,5556-5560", TCP), p("5557", UDP)]), State::Closed);
        assert!(!has_port("RPC", 5555) && !has_port("IPHTTPSIn", 443) && has_port("*", 1));
    }

    #[test]
    fn pfade_vergleichbar_machen() {
        assert_eq!(plain(r"\\?\C:\x\y.exe"), r"C:\x\y.exe");
        assert_eq!(plain(r"\\?\UNC\nas\x\y.exe"), r"\\nas\x\y.exe");
        assert_eq!(plain(r"C:\x\y.exe"), r"C:\x\y.exe");
        let var = |n: &str| (n == "HOME").then(|| r"C:\Users\a".to_string());
        assert_eq!(expand(r"%HOME%\b%c%\100%", var), r"C:\Users\a\b%c%\100%");
    }
}
