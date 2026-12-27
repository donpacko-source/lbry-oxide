# Prüft die installierte Windows-App: Beim Start und beim Handel darf kein Konsolenfenster aufgehen, ein Link nach draußen muss im
# Standardbrowser landen, und KDF muss mit der App enden.
# Der Node startet in der App andere Programme (route, powershell, KDF). Ohne Vorkehrung bekommt jedes sein eigenes Fenster.
# Aufruf: windows-fenster.ps1 -App <Pfad zur exe>
param([Parameter(Mandatory)][string]$App)
$ErrorActionPreference = 'Stop'
$api = 'http://127.0.0.1:5580/api'
$env:LBRY_TEST_NET = '1'   # eigene Treffpunkte: Der Prüflauf soll fremde Nodes und Brücken in Ruhe lassen
$env:LBRY_BRIDGE_HELLO_PORT = '5998'
# Was in dieser Datei steht, führt die Oberfläche der App aus
$env:LBRY_APP_PROBE = Join-Path $env:TEMP 'lbry-probe.js'; Remove-Item $env:LBRY_APP_PROBE -ErrorAction SilentlyContinue

Add-Type -TypeDefinition @'
using System; using System.Collections.Generic; using System.Linq; using System.Runtime.InteropServices; using System.Text; using System.Threading;
public static class Fenster {
  delegate bool Each(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumWindows(Each f, IntPtr l);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  static Dictionary<IntPtr, string> seen; static HashSet<IntPtr> old; static volatile bool run; static Thread t;
  static Dictionary<IntPtr, string> Now() {
    var r = new Dictionary<IntPtr, string>();
    EnumWindows((h, l) => {
      if (!IsWindowVisible(h)) return true;
      var c = new StringBuilder(128); GetClassName(h, c, 128); var k = c.ToString();
      if (k == "ConsoleWindowClass" || k == "CASCADIA_HOSTING_WINDOW_CLASS" || k == "PseudoConsoleWindow") { var s = new StringBuilder(300); GetWindowText(h, s, 300); r[h] = k + ": " + s; }
      return true;
    }, IntPtr.Zero);
    return r;
  }
  public static void Start() {
    old = new HashSet<IntPtr>(Now().Keys); seen = new Dictionary<IntPtr, string>(); run = true;
    t = new Thread(() => { while (run) { foreach (var e in Now()) if (!old.Contains(e.Key)) seen[e.Key] = e.Value; Thread.Sleep(1); } }); t.Start();
  }
  public static string[] Stop() { run = false; t.Join(); return seen.Values.ToArray(); }
}
'@

function Zeige($was, $l) { Write-Host "${was}: $($l.Count) Konsolenfenster"; $l | ForEach-Object { Write-Host "  $_" } }
function Warte($s, [scriptblock]$bis) { $e = (Get-Date).AddSeconds($s); while ((Get-Date) -lt $e) { try { if (& $bis) { return $true } } catch {}; Start-Sleep -Milliseconds 500 }; $false }
function Kdf { @(Get-Process | Where-Object { $_.Path -and $_.Path -like '*\kdf\*' }) }

# Gegenprobe: Ein gewöhnliches Konsolenprogramm muss auffallen, sonst sagt die Messung nichts
[Fenster]::Start(); Start-Process route.exe -ArgumentList 'print'; Start-Sleep 4; $g = [Fenster]::Stop(); Zeige 'Gegenprobe (route mit Fenster)' $g
$gilt = $g.Count -gt 0

[Fenster]::Start()
$a = Start-Process $App -PassThru
$da = Warte 90 { (Invoke-RestMethod "$api/resources" -TimeoutSec 5) -ne $null }
Write-Host "App gestartet: $da"
1..12 | ForEach-Object { try { Invoke-RestMethod "$api/resources" -TimeoutSec 20 | Out-Null } catch {}; Start-Sleep 5 }
$w = [Fenster]::Stop(); Zeige 'App, erste Minute' $w

# Ein Link nach draußen muss im Standardbrowser aufgehen. Dieser zeigt auf den Node selbst, das Netz bleibt außen vor
$marke = [guid]::NewGuid().ToString('N')
Set-Content "$env:LBRY_APP_PROBE.neu" "{const a=document.createElement('a');a.href='http://127.0.0.1:5580/?probe=$marke';a.target='_blank';a.rel='noopener noreferrer';document.body.append(a);a.click();a.remove()}"
Move-Item "$env:LBRY_APP_PROBE.neu" $env:LBRY_APP_PROBE -Force
$link = Warte 30 { $p = @(Get-CimInstance Win32_Process | Where-Object { $_.CommandLine -like "*$marke*" }); $p | ForEach-Object { Write-Host "  $($_.Name)" }; $p.Count -gt 0 }
Write-Host "Link nach draußen geht im Standardbrowser auf: $link"
Get-Process msedge, chrome, firefox -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue

[Fenster]::Start()
# KDF kommt aus dem Internet. Bricht der Download ab, steht der Grund im Protokoll, und es gibt wie für jeden Nutzer einen zweiten Versuch
foreach ($n in 1, 2) {
  try { Invoke-RestMethod "$api/kdf/install" -Method Post | Out-Null } catch {}
  $null = Warte 300 { $script:kdf = Invoke-RestMethod "$api/kdf/status"; ($kdf.bin -and $kdf.coins -and $kdf.electrums) -or (-not $kdf.job.running -and $kdf.job.err) }
  $inst = [bool]($kdf.bin -and $kdf.coins -and $kdf.electrums)
  Write-Host "KDF laden, Versuch ${n}: Programm $($kdf.bin), Coins $($kdf.coins), Server $($kdf.electrums). $($kdf.job.phase) $($kdf.job.err)"
  if ($inst) { break }
}
Invoke-RestMethod "$api/kdf/start" -Method Post -Body '{}' | Out-Null
$lief = Warte 60 { (Kdf).Count -gt 0 }
Start-Sleep 15
$k = [Fenster]::Stop(); Zeige 'Handel eingeschaltet' $k
Write-Host "KDF geladen: $inst, läuft: $lief"; Kdf | ForEach-Object { Write-Host "  $($_.Id) $($_.Path)" }

$a.Refresh(); Write-Host "Fenster der App: $($a.MainWindowTitle)"
if (-not $a.CloseMainWindow()) { taskkill /PID $a.Id }   # beides bittet das Fenster nur, sich zu schließen
$zu = Warte 30 { $a.HasExited }
$weg = Warte 15 { (Kdf).Count -eq 0 }
Write-Host "App geschlossen: $zu, KDF beendet: $weg"

$ok = $da -and $link -and $w.Count -eq 0 -and $k.Count -eq 0 -and $inst -and $lief -and $zu -and $weg
if (-not $gilt) { Write-Host '::warning::Die Gegenprobe sah kein Fenster, die Prüfung auf Fenster sagt auf diesem Rechner nichts.' }
if ($ok) { Write-Host 'BESTANDEN' } else { Write-Host '::error::Windows-Prüfung nicht bestanden'; exit 1 }
