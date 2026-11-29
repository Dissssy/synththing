# Build a branch and run it with a config folder that is kept between runs
# (<repo>\test\config, gitignored), so a test library carries over.
#
#   powershell -ExecutionPolicy Bypass -File testing\run-branch.ps1 -Branch claude/some-branch
#
# It throws away local changes and matches the remote branch exactly. git
# clean skips ignored files, so test\ and target\ stay, but anything else
# not in the branch goes, this script's own folder included. So when it runs
# from anywhere git doesn't ignore (like testing\), it first copies itself
# to test\run-branch.ps1 and runs that copy; run that one from then on.
param([Parameter(Mandatory)] [string] $Branch)

$ErrorActionPreference = "Stop"
Set-Location (git -C $PSScriptRoot rev-parse --show-toplevel)
git check-ignore -q $PSCommandPath
if ($LASTEXITCODE -ne 0) {
    $copy = Join-Path (Get-Location) "test\run-branch.ps1"
    New-Item -ItemType Directory -Force (Split-Path $copy) | Out-Null
    Copy-Item -Force $PSCommandPath $copy
    Write-Host "Copied to $copy (safe from branch switches); running that."
    & $copy -Branch $Branch
    exit $LASTEXITCODE
}
git fetch origin $Branch
git switch -f -C $Branch "origin/$Branch"
git clean -fd
cargo build --release

$exe = Resolve-Path "target\release\synththing.exe"
$root = Join-Path (Get-Location) "test\config"
New-Item -ItemType Directory -Force $root | Out-Null
Start-Process $exe -ArgumentList "--config-dir", "`"$root`""
Write-Host "synththing started (config folder: $root)."
