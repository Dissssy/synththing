# A quick tour of the local app API (docs/API.md) against a running
# synththing: who the token is, now playing, a few songs, playlists, the
# queue, a pause toggle, then live events until Ctrl+C.
#
# Setup: Preferences > Integrations, tick "Let programs on this computer use
# the API", add a program, tick Read and Control, copy its token.
#
#   powershell -ExecutionPolicy Bypass -File api-tour.ps1 [-Token st_...]
param([string] $Token = (Read-Host "Paste a token with Read and Control"))

$ErrorActionPreference = "Stop"
$h = @{ Authorization = "Bearer $Token" }
$api = "http://127.0.0.1:7340/v1"

Write-Host "--- Who am I"
Invoke-RestMethod "$api" -Headers $h | Format-List
Write-Host "--- Now playing"
Invoke-RestMethod "$api/now-playing" -Headers $h | ConvertTo-Json -Depth 4
Write-Host "--- Songs (first 5)"
(Invoke-RestMethod "$api/songs?limit=5" -Headers $h).songs | Format-Table key, file_name, title, artist
Write-Host "--- Playlists"
Invoke-RestMethod "$api/playlists" -Headers $h | Format-Table id, name, smart
Write-Host "--- Queue"
Invoke-RestMethod "$api/queue" -Headers $h | Format-Table file_name
Write-Host "--- Toggling pause"
Invoke-RestMethod -Method Post "$api/commands/toggle_pause" -Headers $h
Write-Host "--- Events (Ctrl+C to stop)"
curl.exe -N -H "Authorization: Bearer $Token" "$api/events"
