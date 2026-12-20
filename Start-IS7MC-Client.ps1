# Launch IS7MC Client (LD Client) using D:\ storage and caches
. "D:\LD Client\scripts\env-d-drive.ps1"
$exe = "D:\ldc-target\release\ld-client-desktop.exe"
if (-not (Test-Path $exe)) {
  Write-Error "Executable not found at $exe. Build it first with: cargo +1.100.0-x86_64-pc-windows-gnu build --release -p ld-client-desktop"
  exit 1
}
Start-Process -FilePath $exe -WorkingDirectory "D:\LD Client"
