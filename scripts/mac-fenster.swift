// Misst auf einem echten Mac, was macOS mit der Größe eines Fensters macht, wenn ein Video aus dem Vollbild kommt.
// Aufruf: swiftc -o /tmp/f mac-fenster.swift && /tmp/f
import Cocoa
import WebKit

func warte(_ s: Double) async { try? await Task.sleep(nanoseconds: UInt64(s * 1e9)) }
func text(_ r: NSRect) -> String { "\(Int(r.minX)),\(Int(r.minY)) \(Int(r.width))x\(Int(r.height))" }

@MainActor final class Probe: NSObject, NSApplicationDelegate {
    var fenster: NSWindow?
    var stapel = false

    func applicationDidFinishLaunching(_: Notification) {
        NSApp.activate(ignoringOtherApps: true)
        let c = NotificationCenter.default
        for n in [NSWindow.willEnterFullScreenNotification, NSWindow.didEnterFullScreenNotification, NSWindow.willExitFullScreenNotification, NSWindow.didExitFullScreenNotification, NSWindow.didResizeNotification, NSWindow.didMoveNotification] {
            c.addObserver(forName: n, object: nil, queue: nil) { m in
                MainActor.assumeIsolated {
                    guard let w = m.object as? NSWindow, self.stapel else { return }
                    let eigen = w === self.fenster
                    print(String(format: "    %.2f", Date().timeIntervalSince1970.truncatingRemainder(dividingBy: 100)), eigen ? "eigenes" : "fremdes", n.rawValue, text(w.frame))
                    if eigen && (n == NSWindow.didResizeNotification || n == NSWindow.didMoveNotification) {
                        for z in Thread.callStackSymbols.dropFirst(3).prefix(26) { print("        ", z.split(separator: " ", omittingEmptySubsequences: true).dropFirst().joined(separator: " ").prefix(150)) }
                    }
                }
            }
        }
        Task {
            for v in ["klein", "zoom", "setFrame", "setFrame etwas kleiner", "gleich in voller Größe"] { await probe(v) }
            NSApp.terminate(nil)
        }
    }

    func probe(_ v: String) async {
        let frei = NSScreen.main!.visibleFrame
        let erst = NSRect(x: 60, y: 90, width: 900, height: 480)
        let w = NSWindow(contentRect: v.hasPrefix("gleich") ? frei : erst, styleMask: [.titled, .closable, .miniaturizable, .resizable], backing: .buffered, defer: false)
        w.isReleasedWhenClosed = false
        let k = WKWebViewConfiguration()
        k.preferences.isElementFullscreenEnabled = true
        let web = WKWebView(frame: .zero, configuration: k)
        w.contentView = web
        w.makeKeyAndOrderFront(nil)
        web.loadHTMLString("<body style='background:teal'>Probe", baseURL: URL(string: "http://127.0.0.1/"))
        await warte(1.5)
        if v == "zoom" { w.zoom(nil) }
        if v.hasPrefix("setFrame") { w.setFrame(v == "setFrame" ? frei : frei.insetBy(dx: 5, dy: 5), display: true) }
        if v.hasPrefix("gleich") { w.setFrame(frei, display: true) }
        await warte(1.5)
        let vorher = w.frame
        print("== \(v): frei \(text(frei)), Fenster \(text(vorher)), gezoomt \(w.isZoomed)")
        fenster = w
        stapel = true
        web.evaluateJavaScript("document.documentElement.requestFullscreen();1")
        await warte(4)
        web.evaluateJavaScript("document.exitFullscreen();1")
        await warte(4)
        stapel = false
        print("== \(v): danach \(text(w.frame)), \(w.frame == vorher ? "unverändert" : "VERÄNDERT")")
        w.close()
        await warte(1)
    }
}

setbuf(stdout, nil)
let p = Probe()
NSApplication.shared.delegate = p
NSApp.setActivationPolicy(.regular)
NSApp.run()
