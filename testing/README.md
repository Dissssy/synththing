# Testing scripts

Helpers for trying a branch by hand on Windows (PowerShell), plus a few
small programs and files for testing particular features. None of them touch
your real settings or the live backend: they use their own config folders.

Their data lives where branch switches can't reach it: `test\` at the repo
root (gitignored) or `%TEMP%`. Only `run-branch.ps1` switches branches, and
it runs from `test\` for that reason (it copies itself there the first time).

| File | What it's for |
| --- | --- |
| `run-branch.ps1 -Branch <name>` | Fetch a branch, match it exactly (local changes are thrown away), build it and run it with `test\config`, kept between runs so a test library carries over. |
| `local-sync.ps1 [-Windows 2] [-Keep]` | Build what's checked out and start a local server with sync on plus app windows using it, for anything that syncs between devices. Steps to sign them in are at its top. |
| `big-library.ps1 [-Count 2000]` | Build what's checked out and open it with a library of thousands of songs, for checking that lists stay smooth. |
| `api-tour.ps1` | Walk through the local app API (`docs/API.md`) against a running app, ending on its live events. |
| `panel-demo.py`, `panel-lists.py` | Small programs that show a panel in View > Apps, with a textbox and buttons, and with lists. Python standard library only. |
| `panel-devices.py` | A panel shown on your other devices too; run `local-sync.ps1` first. |
| `fetch-lrc.ps1 -Song <file>` | Write an `.lrc` beside a song from LRCLIB, for the Lyrics panel. |
| `lyrics\` | Twinkle Twinkle as MIDI with lyrics, karaoke (`.kar`), and with an enhanced (word-timed) `.lrc`. |
| `visualizer-stress.lua` | A visualizer whose frame cost you set, to check the rest of the app stays smooth (Help > Profiler). |

Run the `.ps1` files with `powershell -ExecutionPolicy Bypass -File testing\<name>.ps1`.
