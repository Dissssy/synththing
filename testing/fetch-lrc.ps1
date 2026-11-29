# Writes an .lrc file beside a song from LRCLIB (lrclib.net: free, no key),
# for trying the Lyrics panel with a song of your own.
#
#   .\fetch-lrc.ps1 -Song "C:\Music\Some Song.mp3" -Artist "Artist" -Title "Title"
#
# Leave out -Artist/-Title to search by the file name instead.
param(
    [Parameter(Mandatory)] [string] $Song,
    [string] $Artist,
    [string] $Title
)

if (-not (Test-Path -LiteralPath $Song)) { throw "No such file: $Song" }
$query = if ($Title) { "track_name=$([uri]::EscapeDataString($Title))" + $(if ($Artist) { "&artist_name=$([uri]::EscapeDataString($Artist))" } else { "" }) }
         else { "q=$([uri]::EscapeDataString([IO.Path]::GetFileNameWithoutExtension($Song)))" }
$results = Invoke-RestMethod "https://lrclib.net/api/search?$query" -Headers @{ 'User-Agent' = 'synththing-test (lyrics branch)' }
$hit = $results | Where-Object { $_.syncedLyrics } | Select-Object -First 1
if (-not $hit) {
    $plain = $results | Where-Object { $_.plainLyrics } | Select-Object -First 1
    if (-not $plain) { throw "LRCLIB has no lyrics for that" }
    Write-Warning "Only untimed lyrics found: the panel will show them plain"
    $hit = $plain; $text = $plain.plainLyrics
} else { $text = $hit.syncedLyrics }
$lrc = [IO.Path]::ChangeExtension($Song, '.lrc')
[IO.File]::WriteAllText($lrc, $text, [Text.UTF8Encoding]::new($false))
Write-Host "Wrote $lrc ($($hit.artistName) - $($hit.trackName), $([math]::Round($hit.duration))s)"
