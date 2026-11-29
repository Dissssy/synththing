# Open whatever is checked out with a big library: a throwaway config folder
# with -Count songs (copies of the starter songs, imported every 6 hours
# going back), for checking the Songs list and anything else that has to
# stay smooth with many songs. Nothing touches your real settings or library.
#
#   powershell -ExecutionPolicy Bypass -File big-library.ps1 [-Count 2000]
#
# Each run starts over (it wipes the test folder). The command to open the
# same library again, or with another build, is printed at the end.
param([int] $Count = 2000)

$ErrorActionPreference = "Stop"
Set-Location (git -C $PSScriptRoot rev-parse --show-toplevel)
cargo build --release

$exe = Resolve-Path "target\release\synththing.exe"
$root = Join-Path $env:TEMP "synththing-big-library"
Remove-Item -Recurse -Force $root -ErrorAction SilentlyContinue
$music = Join-Path $root "music"
New-Item -ItemType Directory -Force $music | Out-Null

# The library takes any file named <64 hex digits>.<ext>.
$starters = Get-ChildItem "assets\starter\songs\*.mid"
$sha = [System.Security.Cryptography.SHA256]::Create()
$index = [ordered]@{}
$now = [DateTimeOffset]::UtcNow.ToUnixTimeSeconds()
for ($i = 0; $i -lt $Count; $i++) {
    $bytes = $sha.ComputeHash([Text.Encoding]::UTF8.GetBytes("song $i"))
    $key = (($bytes | ForEach-Object { $_.ToString("x2") }) -join "") + ".mid"
    $from = $starters[$i % $starters.Count]
    Copy-Item $from.FullName (Join-Path $music $key)
    $index[$key] = @{ name = ("Song {0:D4} - {1}" -f $i, $from.Name); imported = $now - $i * 21600 }
}
# Without a byte order mark, which Set-Content -Encoding UTF8 would add.
[IO.File]::WriteAllText((Join-Path $music "library.json"), ($index | ConvertTo-Json))

Start-Process $exe -ArgumentList "--config-dir", "`"$root`""
Write-Host "Started with $Count songs (test folder: $root)."
Write-Host "To open it again: & `"$exe`" --config-dir `"$root`""
