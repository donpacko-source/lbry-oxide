//! Einstieg für die Android-App ohne Webfenster: startet den Node im selben Prozess. Die Oberfläche spricht ihn über 127.0.0.1 an.
use jni::objects::{JClass, JObject, JString};
use jni::sys::jint;
use jni::JNIEnv;
use std::sync::atomic::{AtomicBool, Ordering};

static STARTED: AtomicBool = AtomicBool::new(false);

/// `org.lbrynode.droid.NodeLib.start(context, dir, blobPort, uiPort)`. Mehrfaches Aufrufen schadet nicht.
#[no_mangle]
pub extern "system" fn Java_org_lbrynode_droid_NodeLib_start(mut env: JNIEnv, _c: JClass, ctx: JObject, dir: JString, blob: jint, ui: jint) {
    if STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    // iroh fragt Android nach DNS-Servern und Netzwerkkarten und braucht dafür den Kontext der App (in der Tauri-App macht das die Hülle).
    if let (Ok(vm), Ok(g)) = (env.get_java_vm(), env.new_global_ref(&ctx)) {
        unsafe { ndk_context::initialize_android_context(vm.get_java_vm_pointer().cast(), g.as_obj().as_raw().cast()) };
        std::mem::forget(g);
    }
    let Ok(dir) = env.get_string(&dir) else { return };
    let dir: String = dir.into();
    log_to(&format!("{dir}/node.log"));
    lbry_node::set_restart_handler(Box::new(|| std::process::exit(0)));
    let _ = std::thread::Builder::new()
        .name("lbry-node".into())
        .stack_size(8 * 1024 * 1024)
        .spawn(move || lbry_node::run_embedded(&dir, blob as u16, ui as u16));
}

/// Meldungen des Nodes in eine Datei im privaten Ordner der App schreiben (bei jedem Start neu), sonst gehen sie auf Android verloren.
fn log_to(path: &str) {
    use std::os::fd::IntoRawFd;
    let _ = std::fs::rename(path, format!("{path}.alt"));
    if let Ok(f) = std::fs::File::create(path) {
        let fd = f.into_raw_fd();
        unsafe {
            libc::dup2(fd, 1);
            libc::dup2(fd, 2);
        }
    }
}
