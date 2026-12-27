//! macOS: was ein Fenster dort nicht von selbst kann.
//! - Rückfragen der Oberfläche (`confirm`, `prompt`, `alert`): WebKit zeigt sie nur, wenn die App sie zeichnet. Sonst gilt jede Frage als
//!   abgebrochen, und Löschen, Handeln oder Umbenennen täten nichts.
//! - Herunterladen: Ohne eigene Behandlung bricht das Fenster jeden Download ab.
//! - Bremse: macOS drosselt Apps, deren Fenster verdeckt ist. Der Node soll trotzdem weiter abgeben.
//! - Fenstergröße nach dem Vollbild, Neustart und das mitgelieferte KDF.
use block2::{Block, RcBlock};
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, Bool, Imp, Sel};
use objc2::{sel, MainThreadMarker};
use objc2_app_kit::{NSAlert, NSAlertFirstButtonReturn, NSTextField, NSWindow, NSWindowDidExitFullScreenNotification, NSWindowStyleMask, NSWindowWillEnterFullScreenNotification};
use objc2_foundation::{NSActivityOptions, NSBundle, NSNotification, NSNotificationCenter, NSPoint, NSProcessInfo, NSRect, NSSize, NSString, NSTimer};
use objc2_web_kit::WKWebView;
use std::cell::Cell;
use std::ffi::CStr;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::ptr::NonNull;
use std::rc::Rc;
use std::sync::Mutex;
use tauri::webview::{DownloadEvent, PlatformWebview};

/// Knöpfe in der Sprache des Systems. Die Frage selbst kommt aus der Oberfläche und hat deren Sprache.
fn german() -> bool {
    NSBundle::mainBundle().preferredLocalizations().firstObject().is_some_and(|l| l.to_string().starts_with("de"))
}

/// Stellt eine Frage. `None` = abgebrochen, sonst der eingegebene Text (ohne Eingabefeld leer).
fn ask(text: &str, cancel: bool, input: Option<&NSString>) -> Option<Retained<NSString>> {
    let mtm = MainThreadMarker::new()?;
    // Oben steht fett eine kurze Frage, darunter der Rest
    let short = |s: &str| s.chars().count() <= 90;
    let (head, rest) = match text.trim().split_once('\n') {
        Some((h, r)) if short(h) => (h, r.trim()),
        None if short(text) => (text.trim(), ""),
        _ => ("LBRY Oxide", text.trim()),
    };
    let a = NSAlert::new(mtm);
    a.setMessageText(&NSString::from_str(head));
    a.setInformativeText(&NSString::from_str(rest));
    a.addButtonWithTitle(&NSString::from_str("OK"));
    if cancel {
        a.addButtonWithTitle(&NSString::from_str(if german() { "Abbrechen" } else { "Cancel" }));
    }
    let field = input.map(|start| {
        let f = NSTextField::textFieldWithString(start, mtm);
        f.setFrame(NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(320.0, 24.0)));
        a.setAccessoryView(Some(&f));
        a.layout();
        a.window().setInitialFirstResponder(Some(&f));
        f
    });
    (a.runModal() == NSAlertFirstButtonReturn).then(|| field.map(|f| f.stringValue()).unwrap_or_default())
}

unsafe extern "C-unwind" fn on_alert(_: &AnyObject, _: Sel, _: &AnyObject, text: &NSString, _: &AnyObject, done: &Block<dyn Fn()>) {
    ask(&text.to_string(), false, None);
    done.call(());
}

unsafe extern "C-unwind" fn on_confirm(_: &AnyObject, _: Sel, _: &AnyObject, text: &NSString, _: &AnyObject, done: &Block<dyn Fn(Bool)>) {
    done.call((Bool::new(ask(&text.to_string(), true, None).is_some()),));
}

unsafe extern "C-unwind" fn on_prompt(_: &AnyObject, _: Sel, _: &AnyObject, text: &NSString, start: Option<&NSString>, _: &AnyObject, done: &Block<dyn Fn(*const NSString)>) {
    let empty = NSString::new();
    let answer = ask(&text.to_string(), true, Some(start.unwrap_or(&empty)));
    done.call((answer.as_ref().map_or(std::ptr::null(), |t| Retained::as_ptr(t)),));
}

/// Bringt dem Fenster die drei Rückfragen bei. Die Klasse kommt aus wry, dort fehlen sie.
pub fn dialogs(w: PlatformWebview) {
    // SAFETY: `inner` ist das WKWebView des Fensters und lebt während des Aufrufs, wir sind im Hauptthread.
    let view: &WKWebView = unsafe { &*w.inner().cast() };
    let Some(delegate) = (unsafe { view.UIDelegate() }) else { return };
    let object: &AnyObject = (*delegate).as_ref();
    let class = object.class() as *const AnyClass as *mut AnyClass;
    // SAFETY: Name, Funktion und Signatur gehören zusammen (WKUIDelegate). Gibt es die Methode schon, ändert der Aufruf nichts.
    let add = |name: Sel, f: Imp, types: &CStr| unsafe { objc2::ffi::class_addMethod(class, name, f, types.as_ptr()) };
    unsafe {
        use std::mem::transmute;
        type A = unsafe extern "C-unwind" fn(&AnyObject, Sel, &AnyObject, &NSString, &AnyObject, &Block<dyn Fn()>);
        type C = unsafe extern "C-unwind" fn(&AnyObject, Sel, &AnyObject, &NSString, &AnyObject, &Block<dyn Fn(Bool)>);
        type P = unsafe extern "C-unwind" fn(&AnyObject, Sel, &AnyObject, &NSString, Option<&NSString>, &AnyObject, &Block<dyn Fn(*const NSString)>);
        add(sel!(webView:runJavaScriptAlertPanelWithMessage:initiatedByFrame:completionHandler:), transmute::<A, Imp>(on_alert), c"v@:@@@@?");
        add(sel!(webView:runJavaScriptConfirmPanelWithMessage:initiatedByFrame:completionHandler:), transmute::<C, Imp>(on_confirm), c"v@:@@@@?");
        add(sel!(webView:runJavaScriptTextInputPanelWithPrompt:defaultText:initiatedByFrame:completionHandler:), transmute::<P, Imp>(on_prompt), c"v@:@@@@@?");
        // WebKit merkt sich beim Setzen, was der Empfänger kann. Also noch einmal setzen
        view.setUIDelegate(None);
        view.setUIDelegate(Some(&delegate));
    }
}

/// Kommt ein Video aus dem Vollbild, bekommt das Fenster wieder die Größe von vorher. macOS 26 nimmt dabei sonst das Maximieren zurück, und das
/// Fenster springt von 1920 auf 1180 Punkte Breite (gemessen; macOS 15 lässt es in Ruhe).
pub fn keep_size(w: PlatformWebview) {
    // SAFETY: `ns_window` ist das Fenster dieser Oberfläche, `retain` hält es am Leben. Wir sind im Hauptthread, ebenso die Meldungen.
    let Some(window) = (unsafe { Retained::retain(w.ns_window().cast::<NSWindow>()) }) else { return };
    let before: Rc<Cell<Option<NSRect>>> = Rc::default();
    let (w1, b1) = (window.clone(), before.clone());
    // Das Vollbild eines Videos ist ein eigenes Fenster von WebKit. Geht unser Fenster selbst ins Vollbild, regelt macOS alles
    let enter = RcBlock::new(move |n: NonNull<NSNotification>| {
        // SAFETY: Die Meldung ist während des Aufrufs gültig.
        let ours = unsafe { n.as_ref() }.object().is_some_and(|o| std::ptr::eq(Retained::as_ptr(&o).cast(), Retained::as_ptr(&w1)));
        b1.set((!ours && !w1.styleMask().contains(NSWindowStyleMask::FullScreen)).then(|| w1.frame()));
    });
    let exit = RcBlock::new(move |_: NonNull<NSNotification>| {
        let Some(size) = before.take() else { return };
        let w = window.clone();
        let back = move || {
            if w.frame() != size {
                w.setFrame_display(size, true);
            }
        };
        back();
        // Manchmal ändert das System die Größe erst einen Augenblick danach
        let later = RcBlock::new(move |_: NonNull<NSTimer>| back());
        // SAFETY: Der Block läuft im Hauptthread wie dieser Aufruf.
        unsafe { NSTimer::scheduledTimerWithTimeInterval_repeats_block(0.4, false, &later) };
    });
    let all = NSNotificationCenter::defaultCenter();
    // SAFETY: Die Blöcke nehmen genau eine Meldung. Beobachtet wird, bis die App endet
    unsafe {
        all.addObserverForName_object_queue_usingBlock(Some(NSWindowWillEnterFullScreenNotification), None, None, &enter);
        all.addObserverForName_object_queue_usingBlock(Some(NSWindowDidExitFullScreenNotification), None, None, &exit);
    }
}

/// Downloads landen im Ordner „Downloads“. Ist einer fertig, zeigt ihn der Finder: Das Fenster selbst meldet nichts.
pub fn download(e: DownloadEvent) -> bool {
    static OPEN: Mutex<Vec<(String, PathBuf)>> = Mutex::new(Vec::new());
    let mut open = OPEN.lock().unwrap_or_else(|e| e.into_inner());
    match e {
        DownloadEvent::Requested { url, destination } => open.push((url.to_string(), destination.clone())),
        DownloadEvent::Finished { url, success, .. } => {
            let Some(i) = open.iter().position(|x| x.0 == url.as_str()) else { return true };
            let (_, file) = open.remove(i);
            drop(open);
            if success {
                let _ = std::process::Command::new("open").arg("-R").arg(&file).spawn();
            } else {
                // Der Rest trägt schon den richtigen Namen. Stehen lassen hieße, eine halbe Datei als ganze auszugeben
                let _ = std::fs::remove_file(&file);
                let name = file.file_name().unwrap_or_default().to_string_lossy();
                ask(&if german() { format!("Herunterladen fehlgeschlagen\n{name}") } else { format!("Download failed\n{name}") }, false, None);
            }
        }
        _ => {}
    }
    true
}

/// Öffnet die App noch einmal, sobald dieser Prozess beendet ist. `false`, wenn sie nicht als .app läuft.
/// Tauris eigener Neustart startet die zweite sofort daneben: Dann stehen zwei Symbole im Dock, und das neue Fenster bleibt hinten.
pub fn open_again() -> bool {
    let exe = std::env::current_exe().unwrap_or_default();
    let Some(app) = exe.ancestors().nth(3).filter(|p| p.extension().is_some_and(|e| e == "app")) else { return false };
    // Ist der Prozess weg, hält macOS die App noch kurz für geöffnet, und ein einfaches `open` tut dann nichts. `-n` startet sie auf jeden Fall
    let wait = "while kill -0 \"$1\" 2>/dev/null; do sleep 0.2; done; sleep 0.5; for i in 1 2 3 4 5; do open -n \"$2\" && exit; sleep 1; done";
    // Eigene Prozessgruppe: macOS beendet mit einer App alles, was noch zu ihrer Gruppe gehört
    std::process::Command::new("/bin/sh").args(["-c", wait, "sh", &std::process::id().to_string()]).arg(app).process_group(0).spawn().is_ok()
}

/// KDF (Handel) liegt in der App neben dem Programm, weil es für macOS nirgends fertig zu laden ist (app/kdf/README.md).
pub fn bundled_kdf() {
    if let Some(p) = std::env::current_exe().ok().and_then(|e| Some(e.parent()?.join("kdf"))).filter(|p| p.is_file()) {
        std::env::set_var("LBRY_KDF_BIN", p);
    }
}

/// Der Node arbeitet auch bei verdecktem Fenster in vollem Tempo. Schlafen darf der Mac trotzdem wie eingestellt.
pub fn keep_running() {
    let a = NSProcessInfo::processInfo().beginActivityWithOptions_reason(NSActivityOptions::UserInitiatedAllowingIdleSystemSleep, &NSString::from_str("LBRY node"));
    std::mem::forget(a); // gilt, bis die App endet
}
