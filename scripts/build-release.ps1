# Baut den Node unter Windows und packt ein ZIP nach dist\.
# Aufruf im Projektordner:  powershell -ExecutionPolicy Bypass -File .\scripts\build-release.ps1
$ErrorActionPreference = "Stop"
Set-Location (Split-Path $PSScriptRoot -Parent)
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { throw "Rust fehlt: https://rustup.rs" }

$ver = (Select-String -Path Cargo.toml -Pattern '^version\s*=\s*"(.*)"' | Select-Object -First 1).Matches[0].Groups[1].Value
$name = "lbry-oxide-$ver-windows-x86_64"

cargo build --release
if ($LASTEXITCODE -ne 0) { throw "cargo build ist fehlgeschlagen" }

$dir = Join-Path "dist" $name
if (Test-Path $dir) { Remove-Item $dir -Recurse -Force }
New-Item -ItemType Directory -Path $dir -Force | Out-Null
Copy-Item "target\release\lbry-oxide.exe" $dir
foreach ($f in "README.md","README.de.md","LICENSE") { Copy-Item $f $dir }
Copy-Item "docs" $dir -Recurse
New-Item -ItemType Directory -Path (Join-Path $dir "assets") -Force | Out-Null
Copy-Item "assets\screenshots" (Join-Path $dir "assets") -Recurse
$zip = Join-Path "dist" "$name.zip"
if (Test-Path $zip) { Remove-Item $zip -Force }
Compress-Archive -Path $dir -DestinationPath $zip
(Get-FileHash $zip -Algorithm SHA256).Hash.ToLower() + "  $name.zip" | Tee-Object -FilePath "$zip.sha256"
Write-Host "Fertig: $zip"
