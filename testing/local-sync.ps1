# A local server with sync on, and app windows with their own config
# folders using it as their authority: for anything that syncs between
# devices (settings, playlists, themes, tags, songs moving between devices,
# panels on other devices). Nothing touches the live backend or your real
# settings. Builds whatever is checked out (run-branch.ps1 picks a branch).
#
#   powershell -ExecutionPolicy Bypass -File local-sync.ps1 [-Windows 2] [-Keep]
#
# Then sign the windows in to one identity:
#   1. In window A: Preferences > Online Library (trust the local server when
#      asked), make an identity, then Sign in another device..., Copy link.
#   2. In window B: Preferences > Online Library (trust the server), Sign in
#      with a link..., paste, sign in.
#   3. Turn on "Sync settings and playlists between my devices" in A, then
#      in B (B takes A's). "Show what each sync changed" shows a toast for
#      each change. Skip the welcome window's starter pack in B.
#
# Each run starts over (the test folder is wiped) unless -Keep is given.
# Close the server's window to try going offline; the command to start it
# again is printed at the end.
param([int] $Windows = 2, [switch] $Keep)

$ErrorActionPreference = "Stop"
Set-Location (git -C $PSScriptRoot rev-parse --show-toplevel)
cargo build --release

$exe = Resolve-Path "target\release\synththing.exe"
$root = Join-Path $env:TEMP "synththing-sync-test"
if (-not $Keep) { Remove-Item -Recurse -Force $root -ErrorAction SilentlyContinue }
New-Item -ItemType Directory -Force "$root\server" | Out-Null
if (-not (Test-Path "$root\server\server.json")) {
    Set-Content "$root\server\server.json" '{ "authority": true, "sync": true, "previews": false, "check_uploads": false }'
}

$env:SYNTHTHING_OFFICIAL_URL = "http://127.0.0.1:7381"
Start-Process $exe -ArgumentList "serve", "--data", "`"$root\server`""
Start-Sleep -Seconds 2
$env:SYNTHTHING_OFFICIAL_KEY = (Invoke-RestMethod "$env:SYNTHTHING_OFFICIAL_URL/api/v1/info").key
for ($i = 0; $i -lt $Windows; $i++) {
    $dir = Join-Path $root ([char](97 + $i))
    New-Item -ItemType Directory -Force $dir | Out-Null
    Start-Process $exe -ArgumentList "--config-dir", "`"$dir`""
}
Write-Host "Server and $Windows windows started (test folder: $root)."
Write-Host "To start the server again: & `"$exe`" serve --data `"$root\server`""
Write-Host "A window started by hand needs SYNTHTHING_OFFICIAL_URL=$env:SYNTHTHING_OFFICIAL_URL and SYNTHTHING_OFFICIAL_KEY=$env:SYNTHTHING_OFFICIAL_KEY set."
