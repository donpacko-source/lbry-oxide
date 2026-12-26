# Prüft die Freigabe in der Windows-Firewall mit der fertigen App: Von einem zweiten System aus (Windows-Container) darf vorher niemand
# durchkommen, danach nur zu unserem Programm. Die App läuft dabei ohne Administratorrechte, wie auf einem gewöhnlichen PC.
# Nur für Wegwerf-Rechner: Das Skript stellt die Firewall um, legt einen Benutzer an und lässt Windows ohne Rückfrage zustimmen.
# Aufruf: windows-firewall.ps1 -App <Pfad zur exe>
param([Parameter(Mandatory)][string]$App)
$ErrorActionPreference = 'Stop'
if (-not $env:CI) { throw 'Nur für Wegwerf-Rechner in einem Prüflauf.' }
$api = 'http://127.0.0.1:5580/api'
$script:ok = $true
function Pruefe($was, $ist, $soll) { $g = "$ist" -eq "$soll"; if (-not $g) { $script:ok = $false }; Write-Host ("{0} {1}: {2}{3}" -f $(if ($g) { 'ok    ' } else { 'FALSCH' }), $was, $ist, $(if ($g) { '' } else { " (erwartet: $soll)" })) }
function Warte($s, [scriptblock]$bis) { $e = (Get-Date).AddSeconds($s); while ((Get-Date) -lt $e) { try { if (& $bis) { return $true } } catch {}; Start-Sleep -Milliseconds 500 }; $false }
function Stand { Invoke-RestMethod "$api/firewall" -TimeoutSec 10 }
# Der Node merkt sich den Zustand 20 Sekunden
function Zustand($soll) { [void](Warte 45 { $s = Stand; -not $s.busy -and $s.state -eq $soll }); $s = Stand; if ($s.state -ne $soll) { Zeige-Regeln }; $s.state }
function Stelle($open) {
  Invoke-RestMethod "$api/firewall" -Method Post -Body (@{ open = $open } | ConvertTo-Json) -TimeoutSec 10 | Out-Null
  [void](Warte 90 { -not (Stand).busy }); $s = Stand; "$($s.state) $($s.msg)".Trim()
}
# Zur Fehlersuche: alles, was ohne Nennung eines Programms hereinlässt
function Zeige-Regeln {
  Write-Host (Stand | ConvertTo-Json -Compress)
  $p = Als-Benutzer '--firewall' $true; Write-Host $p.StandardOutput.ReadToEnd()
  $an = @{}; Get-NetFirewallRule -PolicyStore ActiveStore -Enabled True -Direction Inbound -Action Allow | ForEach-Object { $an[$_.InstanceID] = $_ }
  $port = @{}; Get-NetFirewallPortFilter -PolicyStore ActiveStore | ForEach-Object { $port[$_.InstanceID] = $_ }
  Get-NetFirewallApplicationFilter -PolicyStore ActiveStore | Where-Object { $_.Program -in 'Any', $null -and $an[$_.InstanceID] } | ForEach-Object {
    $r = $an[$_.InstanceID]; $q = $port[$_.InstanceID]
    if ($q.Protocol -in 'Any', 'TCP', 'UDP' -and ($q.LocalPort -join ',') -in 'Any', '') {
      $s = $r | Get-NetFirewallSecurityFilter; $t = $r | Get-NetFirewallAddressFilter; $i = $r | Get-NetFirewallInterfaceTypeFilter; $d = $r | Get-NetFirewallServiceFilter
      Write-Host "  $($r.DisplayName) | $($r.Profile) | $($q.Protocol) | Paket=$($_.Package) | Dienst=$($d.Service) | Besitzer=$($r.Owner) | Benutzer=$($s.LocalUser) | Gegenstelle=$($t.RemoteAddress) | Anschluss=$($i.InterfaceType) | Ziel=$($q.DynamicTarget) | $($r.PolicyStoreSource)"
    }
  }
}
function Regeln($datei) { @(Get-NetFirewallApplicationFilter -Program $datei -ErrorAction SilentlyContinue | Get-NetFirewallRule | Where-Object Direction -eq Inbound) }
function Liste($r) { ($r | ForEach-Object { "$($_.Action)/$(($_ | Get-NetFirewallPortFilter).Protocol)/$($_.Profile)" } | Sort-Object) -join ' ' }

# Eine gewöhnliche Firewall: an, und ohne Regel kommt niemand herein
Set-NetFirewallProfile -All -Enabled True -DefaultInboundAction Block -AllowInboundRules True
$pol = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System'
Set-ItemProperty $pol ConsentPromptBehaviorAdmin 0
Write-Host "Benutzerkontensteuerung an: $((Get-ItemProperty $pol).EnableLUA -eq 1)"

# Zweites System
$ping = [Text.Encoding]::ASCII.GetBytes('d1:0i0e1:120:') + (1..20) + [Text.Encoding]::ASCII.GetBytes('1:248:') + (1..48) + [Text.Encoding]::ASCII.GetBytes('1:34:ping1:4ld15:protocolVersioni1eeee')
$aussen = $false
try {
  Start-Service docker
  $bild = 'mcr.microsoft.com/windows/nanoserver:' + $(if ([Environment]::OSVersion.Version.Build -ge 26100) { 'ltsc2025' } else { 'ltsc2022' })
  docker pull -q $bild; if ($LASTEXITCODE) { throw 'Abbild nicht geladen' }
  $gw = (docker network inspect nat | ConvertFrom-Json).IPAM.Config.Gateway
  docker run -d --name aussen --user ContainerAdministrator -v "$($PSHOME):C:\pwsh:ro" $bild ping -t 127.0.0.1 | Out-Null; if ($LASTEXITCODE) { throw 'Container läuft nicht' }
  $aussen = $true
} catch { Write-Host "::warning::Kein zweites System, geprüft werden nur die Regeln: $_" }
$frage = @"
function tcp(`$p) { `$c = [Net.Sockets.TcpClient]::new(); try { `$ok = `$c.ConnectAsync('$gw', `$p).Wait(3000) -and `$c.Connected } catch { `$ok = `$false }; `$c.Dispose(); `$ok }
function udp(`$p) { `$u = [Net.Sockets.UdpClient]::new(); `$u.Client.ReceiveTimeout = 3000; `$b = [Convert]::FromBase64String('$([Convert]::ToBase64String([byte[]]$ping))'); `$e = [Net.IPEndPoint]::new([Net.IPAddress]::Any, 0)
  try { [void]`$u.Send(`$b, `$b.Length, '$gw', `$p); `$ok = [Text.Encoding]::ASCII.GetString(`$u.Receive([ref]`$e)).Contains('pong') } catch { `$ok = `$false }; `$u.Dispose(); `$ok }
"Videos=`$(tcp 5555) Netz=`$(udp 5557) fremd=`$(tcp 8099)"
"@
function VonAussen($was, $soll) {
  if (-not $aussen) { return }
  $x = docker exec aussen C:\pwsh\pwsh.exe -NoProfile -NonInteractive -EncodedCommand ([Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($frage)))
  Pruefe "von außen, $was" ($x | Select-Object -Last 1) "Videos=$soll Netz=$soll fremd=False"
}
# Ein anderes Programm auf diesem Rechner, das ebenfalls wartet
$fremd = Start-Job { $l = [Net.Sockets.TcpListener]::new([Net.IPAddress]::Any, 8099); $l.Start(); while ($true) { $l.AcceptTcpClient().Close() } }

# Ein Benutzer, der Administrator werden darf, es aber nicht ist: So läuft ein Programm auf den meisten PCs
$kw = ConvertTo-SecureString ([guid]::NewGuid().ToString('N') + 'aA1!') -AsPlainText -Force
New-LocalUser pruefer -Password $kw | Out-Null; Add-LocalGroupMember -SID S-1-5-32-544 -Member pruefer
$ort = 'C:\pruefung'; New-Item -ItemType Directory -Force $ort | Out-Null; Copy-Item $App $ort
$exe = Join-Path $ort (Split-Path $App -Leaf)
function Als-Benutzer($argumente, $lesen = $false) {
  $s = [Diagnostics.ProcessStartInfo]::new($exe, $argumente)
  $s.UserName = 'pruefer'; $s.Password = $kw; $s.Domain = $env:COMPUTERNAME; $s.LoadUserProfile = $true; $s.UseShellExecute = $false; $s.WorkingDirectory = $ort; $s.RedirectStandardOutput = $lesen
  [Diagnostics.Process]::Start($s)
}
[void](Als-Benutzer '')
Pruefe 'App gestartet' (Warte 90 { (Invoke-RestMethod "$api/resources" -TimeoutSec 5) -ne $null }) $true
[void](Warte 60 { (Stand).state -ne 'unknown' })

$p = Als-Benutzer '--firewall open raised'; [void]$p.WaitForExit(60000)
Pruefe 'ohne Administratorrechte abgelehnt' ('0x{0:X8}' -f $p.ExitCode) '0x80070005'
Pruefe 'dabei keine Regel entstanden' (@(Regeln $exe).Count) 0
Pruefe 'Zustand am Anfang' (Zustand 'closed') 'closed'
VonAussen 'Firewall zu' $false

# So sieht es nach „Abbrechen“ beim ersten Start aus. Dazu eine fremde Regel mit gleichem Namen und eine enge für unser Programm
'TCP', 'UDP' | ForEach-Object { New-NetFirewallRule -DisplayName 'LBRY Oxide' -Direction Inbound -Program $exe -Protocol $_ -Action Block | Out-Null }
$notepad = "$env:SystemRoot\System32\notepad.exe"
New-NetFirewallRule -DisplayName 'LBRY Oxide' -Direction Inbound -Program $notepad -Action Block | Out-Null
New-NetFirewallRule -DisplayName 'nur eine Adresse' -Direction Inbound -Program $exe -RemoteAddress 203.0.113.7 -Action Block | Out-Null
Pruefe 'Zustand mit Sperre' (Zustand 'blocked') 'blocked'

Pruefe 'freigegeben' (Stelle $true) 'open'
Pruefe 'Regeln danach' (Liste (Regeln $exe)) 'Allow/TCP/Any Allow/UDP/Any Block/Any/Any'
Pruefe 'fremde Regel mit gleichem Namen noch da' (@(Regeln $notepad).Count) 1
VonAussen 'freigegeben' $true
Pruefe 'noch einmal freigegeben' (Stelle $true) 'open'
Pruefe 'nichts doppelt' (@(Regeln $exe).Count) 3

Pruefe 'zurückgenommen' (Stelle $false) 'closed'
Pruefe 'Regeln danach' (Liste (Regeln $exe)) 'Block/Any/Any'
Pruefe 'fremde Regel mit gleichem Namen noch da' (@(Regeln $notepad).Count) 1
VonAussen 'wieder zu' $false

Get-Process -Name ([IO.Path]::GetFileNameWithoutExtension($exe)) -ErrorAction SilentlyContinue | Stop-Process -Force
Stop-Job $fremd; if ($aussen) { docker rm -f aussen | Out-Null }
if ($script:ok) { Write-Host 'BESTANDEN' } else { Write-Host '::error::Prüfung der Firewall nicht bestanden'; exit 1 }
