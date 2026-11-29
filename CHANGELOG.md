# Changelog

What changed in each version of synththing, newest first. The app shows the new parts after an update (and all of it under Help > Changelog...). Changes not released yet are in `changelog.d/`.

## 2.13.0 (2026-11-29)

### Added
- Songs: a new Upgraded date (a column, a smart playlist rule, and `upgraded:` in search) says when a merged song's better copy came in.
- Themes: share any theme as a code. The share button copies the theme as text to send to someone, and the import button takes a pasted code and adds that theme to yours (renamed if you already have one by that name).
- `synththing theme-shot <code>` draws a theme's editor and preview, full height, to a png without opening the app, for trying out themes.

### Changed
- Android: a script's Controls window says controllers don't work on Android, instead of looking for one that never shows up.
- Clean up: merging duplicates now carries their play and skip counts and when they were last played onto the copy kept, along with lyrics kept for them, the LRCLIB lyrics and album art picked for their match, and their places in the queue. Upgrading a song to a better copy no longer starts its counts from nothing, and it keeps the older copy's Date added.

### Fixed
- Play counts of songs removed from every device are now cleared from sync too, instead of coming back with the next sync.
- The log no longer fills with "overflow" warnings when a desktop switches to the mobile layout, or when the window or phone turns or resizes: only frames drawn for the screen as it is now are checked.
- Windows: the main window brought back from the tray after the mini player was put away has its taskbar button again, shows in Alt+Tab, and can be moved.

## 2.12.1 (2026-11-17)

### Added
- Last.fm: after connecting, synththing asks whether to connect your other devices too, and sends the connection (encrypted, never stored) to the ones online. Preferences > Integrations > Last.fm also has a "Connect my other devices" button for later.
- Last.fm: connect your account in Preferences > Integrations to show what's playing on your Last.fm profile and add the songs you listen to to your Last.fm history. Listens wait on the device while Last.fm can't be reached, and a device following another never sends. Works on Android too.

## 2.12.0 (2026-11-17)

### Added
- Expand or collapse every group at once in the Songs list and the Wishlist: a toolbar button, the group headers' right-click menu, and (in Songs) the column headers' menu.
- Phone: Now playing's controls can expand over the whole page, bigger and without the visualizer, as a remote (the up chevron by the time; the down one shrinks them back). Following another device starts with them expanded.
- Smart playlists and rulesets: a number or date rule can compare with another of the song's fields instead of a value, like skips greater than plays, or last skipped after last played.
- Songs search: filters compare two fields the same way, like `skips:>plays` or `skipped:>played`.
- Smart playlist and ruleset editor: a few of your songs show under the rules, two that match and one that doesn't, with each rule's values for them and whether they pass. They change every few seconds.

### Changed
- Phone: album, artist and playlist grids show a small play button in each cover's corner instead of dimming every cover under a big one, and list rows no longer show one (tap the row to open it).
- Choose art is a dialog now instead of a window you could drag around. Clicking a cover selects it, the one in use is marked "In use", and Use this applies your pick (Cancel leaves the art as it was).
- Phone: following another device keeps Now playing's big controls (they drive that device's playing) instead of the small desktop bar.
- Phone: Now playing's star, tag, song info, art and Devices buttons sit in a row of their own under the transport, all the same size.
- Phone: Songs rows show the song's art, and under the name its artist and album (the first two columns) while the list is sorted by name.
- Smart playlist and ruleset editor: how many songs the rules come to is worked out in the background, so typing a rule doesn't stall on a big library.

### Fixed
- Linux: Restart now after an update starts the new version again.
- Preferences > Integrations: the stream URL's Make button has a row of its own, instead of being squeezed one letter wide on a phone.
- Phone: the empty Lyrics, Playlists and Soundfonts pages no longer suggest things a phone can't do (a file beside the song, dragging from Songs, a + button).
- Songs removed from all your devices no longer come back when a device that was offline syncs again.
- Songs removed from all your devices stay removed when a program (such as a downloader on your hub) sends them in again. Importing one yourself still brings it back everywhere.
- Android: the log no longer warns that the UI is stuck while the app plays in the background.

## 2.11.0 (2026-11-12)

### Changed
- Moderation: what went wrong shows in red, and a hub that couldn't be made keeps what was typed for it and says what its owner has to do first.

### Fixed
- A hosted hub's first check of whether it can be reached no longer fails right after it's signed in from the app.
- A hub that can't be reached and sits beside the server is no longer told its address is old or shared.

## 2.10.3 (2026-11-12)

### Added
- A hub set up for you on the server shows up by itself: a window says how much room it has, and Start using it signs it in as one of your devices. It waits in your notifications until you do.
- Moderation > Hubs: a new hub is made for someone by their ID, and they're told about it in their app.
- Moderation: a Hubs tab for the server's admins shows the hubs the server hosts, what each uses of its room and what their storage costs a month, and makes, resizes and deletes them.

## 2.10.2 (2026-11-11)

### Changed
- Hub: it always keeps 1 GB of its disk free for its other data and stops wanting songs once it's full, so your devices keep their new songs instead of sending them around it through the relay. Its log says when it fills up and when it has room again.
- Local API: adding or staging a song that would leave under 1 GB free on the library's disk answers 507 instead of failing partway.

### Fixed
- A disk that runs out of space no longer empties the settings, playlists, wishlist or sync state being saved at that moment.
- Android: the GPU's "Missing downlevel flags" note at start is logged as info now, not as a warning.

## 2.10.1 (2026-11-11)

### Added
- Clean up: "On a matched album" rows. Once one song of an album is matched at MusicBrainz, songs on no album whose titles are its missing tracks (and whose track numbers, lengths or import line up too) are offered to match to it, a row for each album, so their album, artist and numbers are filled in at once.
- Album pages: right-click a greyed-out track that isn't in your library and pick "Match a song in your library..." to pick the song that is it, the likeliest first.
- Online lookup: songs with a title and track number but no album or artist are each looked up once by their title. When three or more of them line up with one release's tracks, title and number alike, they're matched to it and get their album, artist and details.

### Fixed
- Android: the log no longer fills with a "No window" warning each time the app goes to the background.
- A loud song after a quiet one no longer blasts for its first moment: it starts at its own evened-out volume.

## 2.10.0 (2026-11-11)

### Added
- Wishlist: a broom button on the Got it heading takes every wish that came true off the wishlist at once (click it twice to confirm).
- The script editor's problems menu has a Copy all button, which copies every problem the script has, one per line with its line number.
- Type in an exact playback speed or volume: click the value beside the speed or volume slider in the controls bar (or above it, when the bar is narrow) and type, say, 0.9818 for A=432 Hz tuning, then press Enter. Speed shows up to 4 decimals. Dragging the value nudges it.
- Themes now set every color in the app: new colors for things done ("Saved ..." in the status line and its messages, lines added, "Listening"), synththing's own things in the online library, shadows, and the script editor's code (keywords, functions, strings, numbers, comments). Warnings and errors everywhere, the log included, follow the theme's colors.

### Changed
- The seek bar covers only the part of a song that plays: for a song with a start or stop time (Song info > Options), it runs from its start time to its stop time, and the times beside it count from its start time. To see the whole song with those times marked on it instead, pick Whole song, marked under Preferences > Appearance > Seek bar > Start and stop times.
- The theme editor is redone: your themes listed under the built-in ones, the colors in sections (General, Text, Controls, Status, Lists, Code, Shape) with each color's hex beside it, and a preview pinned at the bottom. Change a built-in theme straight away and save it as a copy when you like it. Rename your own with the pencil by its name.

### Fixed
- Android: the app no longer stops responding, and then shows only a grey screen, when Android closes its window in the background (swiping it away from recent apps, closing the mini player, or Android reclaiming it).
- Seeking in a MIDI song is instant now, even far into a long one. It used to play the whole song silently up to the new spot first, which could freeze playback for a long while.

## 2.9.0 (2026-11-07)

### Added
- Visualizer scripts can load PNG and JPEG pictures from their assets folder with `image_load(name)`, as sprites: photos for backgrounds, or pixel art and sprite sheets drawn in any image editor. Pictures load in the background, so a big one never holds up a frame.
- New visualizer, Radial Art: a ring of spectrum bars over the song's album art, or over your own pictures (pick one, or shuffle them song by song), with the time signature or the time in the song in the middle.
- Preferences > Visualizer > Channel toggles can now put a MIDI song's channel toggles in a menu: a button in the Visualizer tab's script bar, its menu checkboxes saying what each channel plays (hold Shift to keep it open). The button stays, greyed out, for songs without channels. This replaces the chips on/off setting, so pick Chips again there if you used them.

### Fixed
- A MIDI song's channel checkboxes wrap onto more rows in a narrow Visualizer tab, instead of running past its edge and making the visualizer wider than the tab.

## 2.8.0 (2026-11-07)

### Added
- Lyrics (View > Lyrics, a page on phones, and a page in the mini player): the playing song's lyrics, from an `.lrc` file of the same name beside the song (kept with the song when it's imported) or from the lyrics in its tags. Timed lyrics follow the song: the line being sung is marked and kept in view, with a bar under it for how far through it the song is, and clicking a line plays from it. Right-click it for line mode: 1 to 5 lines with the one being sung in the middle, the panel made exactly that tall. Where the lyrics time each word (enhanced LRC's `<mm:ss.xx>` word times, a MIDI file's syllables), the line being sung fills in word by word. Lyrics without times show whole, to scroll through by hand, in line mode too. Go to it with Ctrl+G, Y.
- MIDI files' own lyrics show in Lyrics, syllable by syllable, and karaoke `.kar` files play and show their words.
- Preferences > Library > Fetch lyrics from LRCLIB (with the MusicBrainz lookup): songs with no timed lyrics of their own get LRCLIB's (lrclib.net), timed where it has them (over untimed lyrics in their tags). The device that looks albums up finds them, one song at a time in the background; which lyrics each song has syncs to your other devices, which each fetch them once and keep them.
- Visualizer scripts can read the playing song's lyrics with `lyrics()`: what the Lyrics panel shows, line by line with their times (the song's lyrics offset already in) and, where the source times them, each word's.
- Song info > Options > Lyrics offset: moves a song's timed lyrics later (or sooner, below zero) when they're off from the recording. Synced like the song's other options.
- Visualizer scripts can tell the time: `now()` gives today's date and the time of day (local, or UTC), `unix_time()` the seconds since 1970, and `format_time("%H:%M")` turns either into text. In a recording the clock is recording time, so a clock drawn into the video reads as it would have live.
- Visualizer scripts get `noise(x, y, z)`, smooth simplex noise, and `ease("out_cubic", t)`, the common easing curves (sine, quad, cubic, quart, quint, expo, circ, back, elastic, bounce, each in, out or in-out).
- New script > Examples > Everything: a page that calls the script API and shows what each part gives back, to see it all working at once.
- Visualizer scripts can show what's coming up with `up_next()`: the queue's songs, then what the playlist, album or Autoplay plays after them.
- Visualizer scripts can read what the library knows of the playing song with `song_details()`: your edits, tags, whether it's starred, its plays and skips, when it was last played and every other song field, kept up to date as they change.
- Visualizer scripts can read the app theme's colors with `theme()` (background, text, accent, the playing song's color and the rest), to match the look you picked.
- Visualizer scripts can make seeded random generators with `random(seed)`, which give the same numbers for the same seed. In a recording `math.random` is seeded from the song as well, so recording the same song twice gives the same video.

### Fixed
- Recordings on Linux and macOS are named with the local time instead of UTC.
- The controls bar shows every button in its middle again: the last one (Loop, unless moved) went missing because the bar worked its buttons out narrower than they draw.

## 2.7.0 (2026-11-07)

### Added
- Preferences > App > Window > Redraws while playing (desktop): how many times a second the window redraws while a song plays, so the seek bar and time can move smoothly without the mouse over the window. 5 a second unless changed, as before.
- Follow playback (the crosshair button atop Songs and a playlist): the list keeps the playing song in view, scrolling to each song as it starts. Scrolling the list yourself turns it off. It never switches to another list or view.
- Windows: the window is drawn with Vulkan again, which no longer flickers other monitors the way DirectX 12 could. Preferences > App > Window > Graphics switches back to DirectX 12 (from the next launch).
- An offered update shows what it brings: its changelog back to your version, and for a nightly the pull requests merged since the last release, newest first, each linking to its page.
- Updates is laid out like the rest of the app: a card on top says what the check found (the version, Nightly or Branch build, the size) with its buttons, and under it what the update brings, in the changelog's look, down to a marker for the version you have.

### Fixed
- Usage data no longer counts what an older version logged under the version you updated to: counts left unsent at an update are sent under the version they came from, right after the update.
- The Scripting Reference no longer slows every frame while it's open: only the part in sight is drawn.
- With Vulkan on NVIDIA graphics, the window no longer stops showing anything after quick resizes, and resizing no longer leaves a gap or stretches for a frame.
- When a release goes out without this platform's file (an Android build that failed), the updater offers the newest release that has it instead of failing with "release ... has no ...".

### Changed
- The visualizer page for OBS (`/v1/visualizer`) draws at its own size for whichever of `width` and `height` the URL leaves out: resize the Browser Source, refresh it, and the visualizer follows. A new `scale` query argument works like the Visualizer scale preference (`&scale=4` for chunky pixels).
- Preferences > Programs can make a visualizer URL for OBS (Stream URL): pick the pixel scale, whether it plays the audio and a fixed or automatic width and height, and it adds a program for it and shows the URL. Paste a URL back in to change it and copy it again.
- Emoji are drawn with Noto Emoji: flat and the same on every computer and phone, never in colour, and now covering every current emoji.
- Characters the built-in fonts lack (other scripts, rarer symbols) are drawn with an installed font that's found the first time one shows up, instead of reading every installed font at startup. Phones get this too.
- The Songs list is made on a background thread: opening Songs, searching and opening or closing a group no longer hold the app up on a big library. A spinner shows until the list is first ready.
- Groupings' playlists (By Album, By Artist and your own rulesets) are worked out on a background thread too: opening Groupings or Preferences > Rulesets no longer holds the app up, with a spinner until they're first ready.
- Help > Log and Help > Credits & licenses are one Help page in the panels' place, laid out like Preferences, instead of popups: playback and the visualizer keep going while it's open.
- The mini player (click the tray icon) is redesigned: a small strip with the song's art and name, the seek bar and buttons of its own (set in Preferences > Appearance > Mini player buttons, left to right, on as many rows as they take), and a drawer that opens the Queue, Groupings, Soundfonts and the visualizer, the same panels as the window, with all they can do. The visualizer's corner button opens the script picker. The drawer always opens below the strip (the window moves up when there's no room below), and can be resized. Show synththing puts the window back where and as big as it was.
- Clean up and Record are pages in the panels' place too, instead of popups. Clean up's Apply all and Bring back dismissed sit over its suggestions, which fill the page, in a box for each kind (Needs a look first), like Preferences' groups, each folding shut by its heading.

### Fixed
- Anonymous usage data from a build made on someone's own computer (not downloaded) is marked as such, instead of passing for the release it shares a version with.

## 2.6.0 (2026-11-03)

### Added
- Send feedback: when you're signed in, tick "Let me know what comes of this" and you'll get a notification once it's fixed or added, saying which version it's in (or, if it's been asked for before and isn't planned, that it isn't). Unticked, feedback stays anonymous as before. The server keeps who asked until they've been told (it updates its database on start).

### Changed
- The star button in album, artist and playlist headers is gone: one click starred or unstarred every song on the page with no way back. To star several songs, select them (Ctrl+A for all) and right-click > Star, which says Unstar when every selected song is already starred.
- Buttons that can't be taken back now ask first: the first click turns them into a red "Really delete?" (or remove, or clear), and a second click on it does it; a click anywhere else or Esc backs out. That's deleting a tag, a grouping ruleset, a theme or a playlist, removing a song from all devices, clearing songs on none of your devices from your library, and removing a branch build.

### Fixed
- Help > Credits & licenses no longer slows every frame while it's open: only the libraries in sight are drawn, instead of all of them (8 to 11 ms a frame on a phone).
- Song sync no longer stalls the app for tens of milliseconds at a time while songs come in (most of all right after starting): working out which songs this device still wants now happens in the background.
- Help > Log no longer slows every frame while it's open: only the lines in sight are drawn, instead of the whole log.
- Groupings: the songs on an album's, artist's or other group's page are spaced like every other list again, instead of cramped with striped rows taller than the rest and the playing song's outline touching its neighbours.
- Phones: the Script library's list and search bar fit the screen again (the sort dropdown no longer pushes the page 30 points past its right edge), and an empty Wishlist's note wraps instead of running off the side.
- The log (and usage data) no longer warns "UI stuck" or "stalled frame" while the window is in the background, minimized or hidden: with nothing on screen, no frames are drawn, which isn't a hang. A hang in the app's own code is still caught there.
- Android: the app no longer drains the battery in the background. Going to the background could leave it running a whole CPU core flat out, doing nothing, until it was opened again, and with nothing playing it still kept the phone's audio output (and with it the phone) awake.
- The audio output now closes after 10 seconds with nothing to play, and opens again when something plays, on whatever is the default output device by then.

## 2.5.0 (2026-11-02)

### Changed
- Anonymous usage data now says where a problem came up, without saying anything about you: for slow frames, which part of the app took the time; for "UI stuck" and stalled frames, which part it was in and whether the window was in the background, minimized or hidden; for things that don't fit a phone's screen, which page and what kind of thing. Only fixed names from synththing's own code are sent this way, never song names, files or anything you typed. The server counts usage lines per set of these values (it updates its database on start).

### Added
- Discord (desktop): show what you're listening to on Discord, with the song, its artist, a progress bar and its album cover once it's matched online. Off until you turn it on in Preferences > Integrations > Discord; it needs the Discord app running on the same computer, and shows nothing while paused or while following another device.
- Linux: synththing offers once to add itself to your applications menu and app search, with its icon, starting it from where the file is. Preferences > App > Applications menu adds it later (or again after moving the file), or removes it.

## 2.4.1 (2026-11-02)

### Fixed
- The first section of a page (as in What's new, Preferences and Edit layouts) no longer stretches its heading down the whole window, pushing what's in it out of sight.

## 2.4.0 (2026-11-02)

### Changed
- Lists you put in order (Preferences > Appearance > Controls bar, and the phone's Media controls) are dragged by a grip on each row instead of moved with arrows: the row follows the pointer and the others make room where it will land. Drop it past a section line to move it into that section. To take one out, drag it onto the trash that shows in the list's heading while you drag (it turns red and opens); the ✕ on each row is gone.
- The controls bar's devices button stays in its place, greyed out, while no other device is online, instead of disappearing.

### Added
- Show in folder (desktop): opens your file manager with the file selected, from a song's right-click menu and its Song info > File page, a soundfont's right-click menu, and the running visualizer script's buttons in the script picker. Songs show as synththing's own copy in its library folder.
- The Publish dialog shows the script's preview, as the Online Library will show it.
- View in Library (after publishing, and in a notification) shows just that script's details in a dialog, leaving your layout as it is. Going to a panel your locked layout hasn't got shows it in the same dialog.
- A preview the server is making shows dimmed with a spinner in the Library, and the new one appears as soon as it's done.
- Admins can have a script's preview made again from its details, or every preview from Moderation > Server.
- Starred songs can have a color and icon of your own: Preferences > Library > Tags lists Starred first, with the same color and icon pickers as your tags. It syncs with your library, and the arrow puts back the theme's color and the alien.

### Fixed
- Previews count as a recording from the script's first line, so a script that hides its controls when `recording()` is set does it in its preview too.
- Previews made in the app no longer use your saved script data or settings: they match the server's. Previews made before are made again.
- Layout > Edit layouts... looks like Preferences: the layouts are rows in a section, with New layout and Close in its header. Drag a layout by its grip to put the Layout menu in order, or onto the trash in the header to delete it (asking first). A pencil by each name renames it in place, and the showing one is marked.

## 2.3.0 (2026-11-02)

### Added
- The controls bar is yours to arrange: Preferences > Appearance > Controls bar lists its buttons and sliders in a left, middle (kept centred) and right section. Move them up and down (past a line into the next section), take them out, or add shuffle, stop, previous, play/pause, next, loop, devices, volume, speed, a star button and buttons for your own tags, which give the song playing the tag or take it off.

### Changed
- The controls bar stays on one line at any width. When room runs short the sliders shrink, then speed and volume become buttons that open their slider above them, then star and tag buttons fold into a ⋯ list. Star and tag buttons are greyed out while nothing from your library plays.
- Speed is no longer on the controls bar unless you add it.
- The song's name on the controls bar keeps its room next to the status line, which is cut short instead.
- The window can't be made smaller than the controls bar and title bar need, at any UI scale, and zooming in with Ctrl+ grows a window that's become too small.

## 2.2.1 (2026-11-01)

### Fixed
- Assorted backend and CI issues

## 2.2.0 (2026-11-01)

### Added
- Android: the notification, the lock screen and the mini player can have more buttons beside play/pause: previous, next, the song's star, and buttons for your own tags that give the song playing the tag or take it off. They help sort songs out as they play, for example with a "Don't keep" tag. Arrange them in Preferences > Playback > Media controls, most wanted first, as many as you like. Lines show how many fit in the notification and in this phone's mini player.
- Preferences > Library > Tags manages your tags: their color, name, and an icon (a tag's button in the media controls shows its icon). It also says how many songs have each tag, and sets whether the Songs list and menus show its icon, its name or both. Edit tags... and New tag in a song's menu and in Song info lead there.
- A tag button on the phone's Now playing opens a quick list to star or tag the song playing.
- Song info has a Tags page that stars or tags the songs straight away. On a phone, Song info is a page of its own, laid out like Preferences: a list of its pages (Details, Sorting, Options, Tags, File), each opening in its place.
- Android: the notification and the lock screen show the song's art, or its album's tile when it has none.

### Fixed
- Playing a smart playlist, a change to the song playing that makes it stop matching (liking it in an "unrated" playlist, say) no longer ends the playlist: the song plays out and leaves the playlist after, and what was planned to play next stays as it was. Any change to the library also keeps a shuffle's order now, only leaving out songs that stopped matching.
- Android: tapping a text field sometimes only selected it, and a second tap was needed for the keyboard to come up. The keyboard now comes up on the first tap.

## 2.1.1 (2026-11-01)

### Fixed
- Your devices (or a hub on its own) kept sending the song library back and forth every few seconds: numbers like a song's loudness came back from the server a hair different from how they were sent, which every device took for a change. They now read back exactly; it stops once every device, hub included, runs this version.

## 2.1.0 (2026-11-01)

### Added
- Install synththing on Windows: run from a download, it offers once to move itself to its own folder (`%LOCALAPPDATA%\Programs\synththing`), adding itself to the Start menu and to Settings > Apps to uninstall it from. It updates itself there as before. Preferences > App > Install does it any time.
- Start with Windows (Preferences > App > Install, once installed), opening in the tray, as the mini player or as the window.

### Changed
- What synththing has to say or ask at launch (the welcome, usage data, what's new, an update, installing, settings that couldn't be read) is one page in place of the panels, styled like Preferences, instead of popups one after another: a step per page, Back and Next, and the answers taken at Done. The rest of the app waits until it's done. Help's Welcome, Check for updates and Changelog open there too.
- The changelog reads like Preferences: a section per version, its Added, Changed and Fixed as dividers, and What's new marks where the version you had starts, with the older ones folded away.
- View and Layout in the title bar are disabled while Preferences is open, since it takes the panels' room.
- The Wishlist's MusicBrainz search finds what has every word you typed first (in its name or its artist's), instead of anything with any one of them: "Jane! the long faces" finds the song. Quote words to find them together ("the long faces"), and put `artist:` before a word or a quoted name to look for it only in the artist's name. A dropdown searches only artists, albums or songs, and the Advanced button sends MusicBrainz's own search syntax as you type it.

### Fixed
- A big song library stopped syncing: past about 1 MB of song info (a few thousand songs), a device couldn't send the library any more, so songs it added (a hub's downloads, say) never showed up on your other devices. The library is now split over as many pieces on the server as it needs, more as it grows, and a change sends only the pieces it's in. Every device needs this version for its library to sync again.
- Two devices could keep sending the library back and forth, each putting back a song's import date the other replaced.
- Adding a soundfont no longer freezes the window while it loads (several seconds for a big one). It joins the list straight away, and the status line says once it's ready to play, or if this build can't play it.

## 2.0.0 (2026-10-31)

### Added
- Play counts: a song counts as played once you've heard half of it (or it reaches its end), and as skipped when you move on to another song between 2 and 20 seconds in. Songs has Plays, Skips, Last played and Last skipped columns, and Song info's Options tab shows a song's counts with a Reset button. With Songs from my other devices syncing, the counts add up across your devices, and Reset resets them on all of them.
- Smart playlists and rulesets can go by plays, skips, and when a song was last played or skipped, and order or limit by most or least played and most or least recently played (a "Top 25 most played" playlist, say). Search takes plays:, skips:, played: and skipped: too (played:30d, plays:>10).
- Preferences > Playback > Play counts sets when a song counts as played and the window for skips, each as a share of the song or seconds into it (the % / s button switches).
- Even out volume (Preferences > Playback, on by default): every song plays about as loud as the next, brought to -14 LUFS (or what you set). How loud a song is comes from its ReplayGain tags, else your hub (or, without one, a computer) measures it once in the background and your other devices use that. A song's Volume adjust goes on top. MIDI files aren't evened out yet.
- Keep albums' own balance (Preferences > Playback, under Even out volume): an album is turned up or down as a whole, so its quiet songs stay quieter than its loud ones. It goes by the album's ReplayGain tags, else by how loud its songs are together.
- A Loudness (LUFS) column in Songs, for smart playlists and sorting too.
- Pick a picture for a playlist with the picture button on its page: it shows on its tile and its page instead of its initials. It goes along with the playlist to your other devices.
- Pick a picture of your own for an album (Choose art > Pick a picture...) or an artist (the picture button on their page); it syncs too.
- Fill in missing art (Preferences, under online lookups, off by default): albums with no art in their files or at the Cover Art Archive get the iTunes Store's cover of the album named just like them, and artists get their picture from Wikidata. Your hub does it in the background (or, without one, a computer), and the pictures sync to your other devices. A picture you choose always comes first.
- Compressed SF3 soundfonts (like GZDoom's or MuseScore's) work: add one like any `.sf2`, no converting first. Their samples are unpacked once as the soundfont loads.
- The Queue (once Up next) shows the song playing at the top, then what's queued, filled out (faded) with what the playlist, album or list playing goes on to, up to 5 songs (Preferences > Playback > Songs coming up). All of the queue shows, however long. Shuffled picks hold, so what it shows is what plays.
- The Queue on phones: the menu has it, under Now playing.
- Now playing on phones has a star button and a Song info button for the song playing, and an art button that shows the song's art instead of the visualizer: its own or its album's, else its artist's picture.
- Continue here, in the Devices popup and on the bar while following another device: plays that device's song on this one from where it is (through the same playlist, if you have it), and the other device follows this one.
- Visualizer scripts and programs using the Local API can pass each other values: `shared_get`/`shared_set` in scripts, `/v1/shared` in the API, with a `shared_changed` event. It's in memory only and empties when you pick another visualizer or restart it.
- Anonymous usage data, if you say yes (synththing asks once; Preferences > App > Usage data changes it): once a day, how often each kind of warning and error came up, and crashes as soon as synththing runs again, plus how long frames took on what kind of hardware (graphics chip, cores, memory) and with which layout, visualizer pixel scale and window size, to tune the defaults by. It says only where in the code something happened and which message it was, never what the message was filled in with: no song names, files, account or anything that says who you are. See what's sent shows the next report. Branch builds never send it.
- Servers: `synththing admin usage` shows the usage data as a tree (version, platform, level, target, signature) and clears parts of it, `synththing admin usage-perf` shows the frame times, and `synththing admin usage-rules` sets which log lines are kept.
- Servers: feedback intake collects the usage data too (`/api/v1/intake/usage`) and files crashes and frequent errors as issues, each line only once: the server remembers which issue it became.
- Help > Support synththing opens Ko-fi, for anyone who wants to chip in. The website and docs link it too.

### Changed
- In Songs (grouped) and the Wishlist, the header of the group you're scrolled into stays pinned to the top of the list until the next group's header pushes it out of the way.
- A playlist's page looks like an album's: its tile, name, count and length at the top, with Shuffle and Star them all next to Play, and a find-in-here box that narrows its songs.
- While following another device, media keys, the phone's media buttons and the local API's seek drive that device's playing, as the transport does.
- Check again under your hub, in the sync settings, also has the hub check its addresses from the internet again, instead of only after its next 6-hourly check.

### Fixed
- Songs in a format synththing can't read no longer put an error in the log each time their info or art is read.
- Playing music uses less power, so a phone playing in the background stays cooler: the audio thread now sleeps while nothing plays and wakes far less often while something does, and a MIDI song copies the whole synth half as often.
- On Android, the media controls (notification and lock screen) no longer go away after playing in the background for a long while: the playback service stays running while paused too, so the paused notification can only go by swiping synththing away from recent apps.
- Preferences fits on a phone's screen again: sliders, dropdowns and the (i) buttons no longer run off the right edge.

## 1.8.3 (2026-10-28)
- Added a docker image for the websites so i can be lazy. if you screenshot this changelog entry and send it to me on discord i'll give you a thumbs up emoji reaction.

## 1.8.2 (2026-10-28)
- Nothing. Literally not a thing.

## 1.8.1 (2026-10-28)

### Added
- Only through my hub, once I have one (under Songs in What this device syncs): the device sends its songs only to your hub and takes songs only from it, directly or through the relay, and your other devices send it none.

## 1.8.0 (2026-10-28)

### Added
- Your devices show your hub under Your devices in the sync settings: whether this device reaches it directly or through the server (check again with the button), and whether each of its addresses works from the internet, with what to fix if one doesn't.
- Your devices get a notification when your hub hasn't been reachable from the internet for about 18 hours (3 checks by the server in a row), saying what to fix, and another once it's back. The server keeps checking an address that has worked every 6 hours, even while the hub is down.

## 1.7.7 (2026-10-28)

### Added
- Your hub checks that its address works from the internet, as it starts and every 6 hours, and logs what to fix if it doesn't (the port isn't forwarded, the name points at an old address, ...). `synththing hub check` checks now. Update the server first: the check comes from it.

### Changed
- A visual pass to tie the app's look together:
  - The bottom bar uses the window's full width: the song's title over its playlist and soundfont, the seek bar between the times, then the devices button at the left (while another device is online), the transport in the middle (play bigger), and speed and volume at the right. The speed icon puts it back to 1x.
  - Pause looks like the playing row in lists (tinted and outlined in the playing color), on the desktop, the phone layout and the tray panel.
  - Panels have no outlines and no lines between them, and the open tab is one shape with its panel. A panel alone in its spot has no tab bar at all: drag it by the handle on its top edge. Tabs have no close buttons, since View shows and hides panels. Dragging a tab tints where it would land.
  - Playlists and groupings show a play button in the middle of the art (list and grid), under the pointer.
  - Up next clears with an icon button, and shows no column headings while it's empty.
  - The window draws its own frame: the menu bar is the title bar (drag its empty middle to move the window, double-click it to maximize), with minimize, maximize and close at its right, and the window's edges resize it. Preferences > App > "Use the system's window frame" brings the system's back. The synththing menu is gone: Preferences and Record are buttons on the bar, Quit is Ctrl+Q, the tray's menu, or closing the window.
  - The star column sits closer to the song names.
  - The title bar's buttons sit together at its right (View, Layout, Record, Preferences, Help, Feedback, Notifications), labelled when there's room, icons when not, and all in one menu in a very narrow window.
  - Layouts have their own menu on the title bar. Every layout is one of yours: Listening is the one you start with, and Watching, Script writing and Sprite editing are templates in Layout > New layout..., which makes a layout from one of them or from the current arrangement. "Lock layout" keeps a layout's panels from being moved or resized, without the handles or their room (a new layout starts locked). Edit layouts... renames and deletes them (deleting asks first). Mobile layout moved there too.
  - Preferences are regrouped into Appearance, Playback, Browsing, Library, Visualizer, Account, Keyboard, Integrations and App, each in sections drawn like a list: outlined, a header row on top, the rows striped. Settings line up in one column of labels and controls with the (i) at the end of each row, the pages are pills with icons, and Preferences opens in place of the panels, between the title bar and the bottom bar, instead of over everything: playback and the visualizer carry on (nothing pauses for it anymore), and the X at its top, Esc or the Preferences button closes it. Song names moved to Browsing, Recording to Visualizer, Updates and the window to App, storage and Repair library to Library, and "Search looks in" is toggle chips split into song info, sort names and the file. Each section has an icon, some a hint line. Song names shows how many songs each pattern names, and a { } menu by each one puts a field in where the cursor was, in place of the list of every field. Recording settings are a row each (size, frame rate, quality, where videos are saved, the encoder), and the Record window is laid out in the same sections. Record moved from the title bar to a red record button above the visualizer. Account opens with an identity card: your #ID with a copy button and a colored badge, this device's name, whether it's syncing, the recovery email and the sign-in buttons, with the rarer actions (passphrase, export, import, recover, new key, deleting or restoring your data) behind its ⋯ menu; Sync and the Online Library sit below it in their own sections. Sync is a row each: the switch, your devices (remove one with its x) and the testing toast. What this device syncs is its own section, closed at first, with a row per category showing how many of its settings sync, opening to a row for each. Songs removed from this device and songs on none of your devices are their own sections, a row per song with fetch again and remove from all devices as icon buttons. Library's Rulesets are a section with a row per ruleset (an eye to hide it from Groupings, built-in ones too, a lock on the built-in ones, how many playlists it makes, view or edit and delete as icon buttons), a warning by a ruleset that leaves songs out (hover for how many and why, click to fill it in), and New ruleset... as its last row. Storage is a section with the total in its heading, a row per kind with a bar of its share, and Repair library... as its last row. Keyboard's commands are split into Playback, Visualizer and recording, Panels, Lists and App sections across the full width, a row each: + to add keys, the keys, and at the right reset (when changed) and "This device only" as an icon toggle. App's Getting started section is gone from the desktop, where Help has the welcome window and the tour; the mobile layout keeps its welcome button. Integrations is split into Media controls, Local API (the switches, the port with where it's listening, the docs link) and Programs, whose permissions are a checkerboard so a tick's row and column are easy to follow, with remove (asked first) by each program's name; Enter adds a program, and its new token shows in full with copy before it.
  - The Visualizer, Playlists and Up next buttons are gone from the bottom bar: View shows and hides panels. While the layout is locked, View's checkboxes (and V for the visualizer) are locked too, since which panels show is part of the layout.
  - Songs: + is one Import menu (songs or a folder), the search box always says how many songs are listed ("12 of 340 songs" while a search or filter narrows them), and number columns (length, year, plays...) sit at the right of their column so they line up. In every list, striped rows are now the same height as the plain ones, and rows keep the same room at their left as at their right.
  - Up next and Soundfonts are laid out alike: a row with their buttons and how many they hold, then column headings (Soundfonts: Name and Size, the size resizable and lined up at the right).
  - An empty panel (Songs, Soundfonts, Up next, Apps, Groupings, or the window with nothing open) says so in the middle of the panel, on short lines that fit narrow windows.
  - The wordmark plays a little sound when it hops, at the volume slider's volume.
  - Fullscreen (F, and the button at the bottom left) is gone, with its own layout: with the app's own window frame it was the same as maximizing. The Fullscreen visualizer (F11) stays, and Esc still leaves it. Scripts' `display_mode()` no longer returns "fullscreen".

## 1.7.6 (2026-10-27)

### Fixed
- A hub works out what of a wished album is here as the app does: it asks MusicBrainz for the album's tracks, so programs reading its wishlist (`got`, `missing`) no longer see an album you have as still wanted.

## 1.7.5 (2026-10-27)

### Added
- The local API says which tracks of an album partly got are still `missing` (`GET /v1/wishlist`), and a staged song's `duplicates` already in the library (and whether it's `better` than them), so a program can fetch just what's missing and leave out what you have.

### Fixed
- A wished album's count ("101 of 109") goes by the edition its page lists, the same tracks it shows as here, rather than by an edition this device doesn't know.

## 1.7.4 (2026-10-27)

### Added
- Join another device from the Devices button, or Bring one here: the device following pauses, and its transport (and hotkeys) shows and drives the other's playing until you press Leave, play a song on it, or the other goes offline.
- Listen to synththing from another device or OBS: with the new **Listen** permission, `/v1/audio/stream` sends what plays (before the volume slider) as a live WAV, `/v1/audio` is a page that plays it with little delay, and `/v1/visualizer?audio=1` shows the visualizer and plays the sound with it, so one Browser Source gives OBS both. See docs/API.md.
- Control your other devices from the Devices button: play, pause, previous, next, and seek on each one's bar.
- See what your other devices are playing: with sync on, a Devices button by the transport (under the visualizer picker on a phone) shows up while another of your devices is online, listing each one with its song, artist and where it is.
- Songs go straight to and from your hub: devices that reach it (on your network, or at its public address with port 7390 forwarded) send it the songs it lacks and take theirs from it directly, with no size limit, and the relay carries the rest. Devices sending at once split the songs between them, the rarest first. Set where it's reached with `SYNTHTHING_HUB_URL`. See docs/HUB.md.
- Live messages between your devices, such as panels shared to your other devices, go through your hub while a device reaches it, and through the server otherwise.

## 1.7.3 (2026-10-27)

### Added
- A hub hosts programs' panels for your devices: let one in with `synththing hub token <name> --grant read,panel,share` and its panel shows in the Apps tab on your other devices, as one shared from a PC does.

## 1.7.2 (2026-10-27)

### Fixed
- A wishlist that can't be read (saved by a different build, say) is set aside as wishlist.json.unreadable-<time> and the app says so, keeping the wishes that can be read, instead of starting empty and being saved over.

## 1.7.1 (2026-10-27)

### Added
- A hub answers the local API: let a program in with `synththing hub token <name> --grant read,add_songs`, and it can read the library and the wishlist, add songs and check them first, as with the app (playing aside: a hub plays nothing). `SYNTHTHING_API_LAN=true` lets in other Docker containers. See docs/HUB.md.

## 1.7.0 (2026-10-27)

### Added
- Panels on your other devices: a program you also allow to Show on my other devices (Preferences > Integrations) has its panel in the Apps tab of every device you've signed in with sync on, as "Program · device". What you do there reaches the program like on its own device, saying which device it was. It travels sealed with your sync key through the server, which keeps none of it.
- Panels can hold lists: rows with a subtitle and up to two buttons, and rows that stand for a song (with its art: click to play, right-click to queue) or a wish. Programs change one element without resending the panel (`PATCH /v1/panel/elements/{id}`) and hear when their panel comes into view or leaves it. In the mobile layout, Apps is in the menu while a program has a panel.
- Programs can show a panel of their own: with the new Show a panel permission (Preferences > Integrations), a program sends `PUT /v1/panel` with labels, textboxes, buttons and rows, and it shows in the new Apps tab (View > Apps), under a chip with the program's name. What the user types and clicks reaches the program as `panel` events on its event stream, and the panel greys out while the program isn't running. See docs/API.md.
- Run a hub: `synththing hub` is one of your devices with no window that keeps every song, for an always-on machine (a home server, a NAS, a VPS, or Docker with deploy/hub.compose.yml). Sign it in with `synththing hub pair '<link>'` and your devices' songs stream to it, and from it to each device once that's open. See docs/HUB.md.
- The local API tells programs only what changed: `GET /v1/songs?since=<revision>` gives the songs that came or changed since an earlier answer, and the keys of those that left. See docs/API.md.
- Programs can check songs before adding them: `/v1/staged` takes a file and reads it without putting it in the library, `/v1/staged/check` matches what's staged at MusicBrainz (and says which wishes it would fill), and `/v1/staged/{key}/import` adds it as checked without sending it again. See docs/API.md.
- The local API has the wishlist: `GET`, `POST` and `DELETE /v1/wishlist` (an artist comes with the albums of theirs wished for), notes, `GET /v1/musicbrainz/search` and an artist's albums and a release's track list at MusicBrainz to wish from, and a `wishlist_changed` event. See docs/API.md.
- Filter the Wishlist: its box takes kind:album, got:no (partly, yes), type:ep, artist:, title:, note:, addedby:, year:2010..2019 and added:30d, with completion, and words found in a wish's title, artist or note. In the Songs search and smart playlists, is:wished finds the songs filling a wish and wish:"Album name" those filling that one (is:wished added:30d is what came in from your wishlist lately).
- Wish for an artist's albums: search MusicBrainz for the artist in the Wishlist, right-click them in By Artist, or use the gift on their page or in Song info. Click them in the Wishlist to see their albums at MusicBrainz (Albums and EPs, or tick other kinds to show) and tick the ones you want: those go on the wishlist under the artist, and the artist's got once they are. Open an album there (or click a wished album) to untick the songs you don't want, or tick just the ones you do. The kinds shown are chips. Click an artist or album in the search results to open its page before wishing for it, and songs you already have are marked Here. An artist's page in By Artist lists their albums you don't have, faint, under Not in your library. Artists not matched at MusicBrainz get a wish for anything by their name.
- Wish for the rest of an album from the library: right-click a song (or an album in By Album), or use the gift on an album's page or in Song info, on an album matched at MusicBrainz that isn't all here (its tracks are asked of MusicBrainz first if this device hasn't kept them). By Album shows the albums on your wishlist you have none of yet, dimmed with a gift (the gift button hides them); click one to see it in the wishlist. An album's page lists the songs of its MusicBrainz release you don't have, faint, in their places.
- A wishlist (View > Wishlist, or Wishlist in the phone menu): search MusicBrainz for albums and songs you want and add them, or wish for something by name. Each wish shows as Wanted, Partly got ("7 of 12") or Got it as matching songs reach your library, with a note when one comes true; click one to play what's here. It syncs between your devices with the rest (Preferences > Online Library > Wishlist).
- Write scripts in your favorite editor: the scripts folder now has the script API's definitions for the Lua language server, so VS Code's Lua extension (or Neovim, Zed, JetBrains) gives completion, hover help and type checks for every synththing function. Open the folder and go.
- The Scripting Reference lists every function with the version it came in, and has a new Tables section with every table scripts get and give, field by field.
- Visualizer pixel scale (Preferences > Visualizers): visualizers now draw at your screen's full resolution (4x by default on phones), or at 2x, 4x and up for chunkier pixels and faster drawing. It replaces the old cap of about 1280x720 pixels and stays on each device.

### Changed
- Groupings' list view and the Wishlist's MusicBrainz results are drawn like the other lists: striped rows, the same hover and selection, and Ctrl/Shift+click to select.
- The app talks to one server, synththing.p51.nl: the list of library servers in Preferences > Online Library is gone, along with remix links to scripts on other servers. Its key is built in, so signing in another device, sync, notifications and the rest work from launch without opening the Online Library first. Testing against a server of your own works with the `SYNTHTHING_OFFICIAL_URL` and `SYNTHTHING_OFFICIAL_KEY` environment variables.

### Fixed
- Scripts using `blit`, `read_asset`, `list_assets`, `midi_send`, `sound_register`, `sound_play` or the `assets` option are no longer offered to 1.5.0, which doesn't have them (they came in 1.6.0).

## 1.6.0 (2026-10-23)

### Added
- Doom, a new game visualizer (New > Games): plays the first maps of a Doom WAD you put in a `doom.lua.assets` folder next to it (shareware DOOM1.WAD or Freedoom), with the map's music on your soundfont, its sound effects, and fights with zombies, imps and demons.
- Scripts can keep the cursor in the window for mouse look in any view, not just the dedicated fullscreen, and `mouse_delta()` is raw mouse motion while the visualizer has focus, so turning doesn't stop at the edge.
- SF3 soundfonts (compressed samples, like GZDoom's) are refused with a tip to convert them, instead of playing as loud noise.
- Scripts can draw a whole palette image in one call (`blit`), read and list data files in a `<script>.lua.assets` folder next to them (`read_asset`, `list_assets`, and `script_options({ assets = true })` for a button that opens it), send raw MIDI messages to their synthesizer (`midi_send`), and play sound effects from samples (`sound_register`, `sound_play`).

## 1.5.0 (2026-10-23)

### Added
- The local API shows Shuffle, Loop and Autoplay with what's playing, and can set them (`POST /v1/modes`).
- The local API lists your soundfonts and can switch which one MIDI songs play with (`GET /v1/soundfonts`, `POST /v1/soundfonts/{id}/use`). What's playing tells which soundfont a MIDI song plays with, and a `soundfonts_changed` event tells when the list or the one in use changes.
- The local API can reorder the play queue (`POST /v1/queue/move`).
- Programs allowed to Edit library can make, rename and delete playlists and reorder their songs through the local API.
- Song downloads from the local API answer `Range` requests, so a player can stream a song and seek in it.
- The local API streams the visualizer live as MJPEG (`/v1/visualizer/stream`, or a page for OBS's Browser Source at `/v1/visualizer`), drawn at the size the program asks for, and gives single pictures (`/v1/visualizer/frame.jpg`). Scripts see `playback().streaming`. It keeps drawing while watched with its tab hidden or the window minimized, and OBS's Browser Source no longer shows an old copy of the page.
- Now playing, a new visualizer for stream overlays: a pixel-art card with the song's title, artist, time and album art, in the album's colors, see-through around it. In OBS, add a Browser Source with the local API's visualizer page and `&format=png`.
- Script text draws Japanese, Korean and Chinese with the built-in Noto fonts, instead of `?`.
- Script color settings can let you pick their opacity too (`alpha = true`); Now playing's card background does.
- Scripts can read the playing song's title, artist and album (`playback()`), and draw its album art (`album_art()`, which also gives the color it's mostly made of).
- FFT, Pulse, Keyboard, Letters and Dashboard have a Background opacity setting: below 1 the background is see-through, for OBS.
- The See-through button above the visualizer shows see-through visualizers' transparency in the app; off (the default), they're shown over black, so they stay readable on every theme.
- Visualizers can have see-through frames: `script_options({ transparent = true })`. Each frame starts transparent, `clear()` keeps its alpha, and the clear color's alpha fades the last frame out. The local API can send the visualizer as PNG pictures (`?format=png` on the stream, `/v1/visualizer/frame.png`), which keep them see-through, for OBS's Browser Source; recordings and JPEG frames show them over black.
- The local API lists the visualizer scripts and can switch which one draws (`GET /v1/scripts`, `POST /v1/scripts/{id}/use`), with a `scripts_changed` event.
- The local API gives songs' album art and your Groupings (each ruleset's playlists), and can group any search by artist, album, genre, year or tag.
- The local API can seek to an exact point and set the volume (`POST /v1/seek`, `POST /v1/volume`), and an event stream can ask for only the events it wants.
- Programs you allow to Edit library (a new permission, off until you tick it) can star songs, tag them, and add songs to playlists or take them out through the local API. A new `playlists_changed` event tells when any playlist changes.
- The local API can see and change the play queue (`/v1/queue`), and a `queue_changed` event tells when it changes.
- Programs you allow to Download songs (a new permission, off until you tick it) can copy songs' files out of your library through the local API.
- A play queue: right-click songs (or an album, artist or playlist) for Play next or Add to queue, and the Up next button by Shuffle opens the Up next tab (View > Up next, or G then U): the queue with the Songs list's columns, where a click plays a song now, songs drag in from Songs and Groupings, rows drag to reorder, and right-click moves songs to the top or takes them out. Queued songs play after the one playing, then the playlist or list it was playing from carries on. A playlist's or album's songs go in in order, or shuffled while Shuffle is on.

### Changed
- Preferences > Integrations shows programs as a table: one row per program, a column per permission (hover an icon for what it allows).
- Audio files (MP3, FLAC, OGG and the rest) are always songs now, alongside MIDI: the Show audio files setting is gone.
- A single click plays a song again (and uses a soundfont, or plays a playlist's song), leaving the selection as it was; Ctrl+click and Shift+click select rows without playing them. While rows are selected, a line under the list says how many, with a button to clear them; Esc clears them too.

## 1.4.0 (2026-10-23)

### Added
- A local API for your own integrations (Preferences > Integrations, desktop only, off by default): programs on this computer can see what's playing, search your songs and playlists, follow events (song changed, paused, seeked, library changed) and run any command the keyboard can, including new Play and Pause commands. Each program gets its own token, allowed to read, control or both. See docs/API.md.
- synththing shows in your system's media controls: media keys, the volume overlay on Windows, Now Playing on macOS and MPRIS on Linux (so desktop widgets, KDE Connect and Home Assistant's MPRIS support see it too). Play, pause, skip, seek and volume work from there. On by default; Preferences > Integrations turns it off.
- Programs can add songs to your library through the local API, only when you tick Add songs for them. Each song one adds is marked with its name on all your devices: search `addedby:name` to find them, and Preferences > Integrations can remove everything a program added in one go.
- The local API can play a song or playlist (`POST /v1/play`), and can be let in from the local network as well as this computer (off by default; it's unencrypted, so only on a network you trust). While it's off, requests through a proxy or from web pages are turned away.

## 1.3.1 (2026-10-21)

### Added
- Search filters in Songs: type key:value terms beside (or instead of) your search, like `type:mid`, `artist:bonno`, `year:1990..1999`, `length:>3:00`, `added:30d`, `tag:chill`, `is:starred` or `has:album`, and put - in front of one to leave those songs out (`-type:mid`). With only filters, the list stays sorted and grouped. Hover the search box for all of them.
- Three ways to match: as typed or in 'single quotes' fuzzily (`artist:'daft pk'`), in "double quotes" closely (the same past case, spacing and punctuation: `artist:"daft punk"`, or a phrase in the search), and after a ^ exactly (`artist:^"Daft Punk"`). Smart playlists can use "is like (fuzzy)" and "is exactly (case too)" rules, and their "is" sees past punctuation too.
- The search looks in your Songs columns too (the ones you've picked, shown or not), and highlights what it matched. Preferences > Songs > Search looks in leaves out what it shouldn't.
- The search box completes filters: their keys, then your artists, albums, genres, tags... (only those of the songs your other filters keep): Tab or a click puts one in, the arrows pick, and Alt switches it between fuzzy, close and exact. A filter that doesn't make sense (`year:soon`) is underlined, saying why on hover. It says how many songs it found, Ctrl+F or / goes to it and Esc empties it.
- Lengths, sizes and dates the way you'd say them, in the search and in smart playlist rules: a length as 6:00, 1:02:30, 6m, 90s or 1h2m (a bare number is now minutes, not seconds), a size in MB or as 800kb or 1.2gb, added as 12h, 30d, 2w, 6mo or 1y ago, or in a year, month or day (`added:2026-10` is all of October). Numbers, lengths, sizes and dates take >, <, >=, <= and ranges, open-ended too (`length:3m..5m`, `track:..3`, `added:2026..`), and `year:90s` or `year:1990s` is a decade. A rule's value that doesn't make sense shows in the warning color.
- Save a search as a smart playlist (the engine button beside it): its filters become the rules, and the editor says what couldn't be one.
- Remove songs from all your devices: with your song library syncing, removing songs offers "Remove from all my devices", and your other devices delete them too. A song you'd only removed from one device can go everywhere from the sync settings' "Songs removed from this device" list. Importing a song again brings it back everywhere.
- Command palette: Ctrl+Shift+P lists what the app can do with its keyboard shortcut beside it. Type to filter, Up/Down and Enter (or a click) to run one, Esc to close.
- Change the keyboard shortcuts: Preferences > Keyboard lists every command with its keys. Click a key to change it, + to add another, right-click one to remove it, or Reset. A key bound to two commands shows in the warning color. Your keys sync with your other devices (Keyboard shortcuts, under App in what syncs), and "This device only" keeps a command's keys to the device you're on.
- Key sequences: a command's keys can be up to three presses one after another. Ctrl+G then a letter goes to a tab (S Songs, G Groupings, F Soundfonts, V Visualizer, E Script Editor, R Scripting Reference, P Sprite Editor, L Online Library), and Ctrl+Tab and Ctrl+Shift+Tab step through the open tabs. Holding Ctrl through the letter works too. A moment into a sequence, a panel at the bottom lists what can follow; Esc cancels. Set your own in Preferences > Keyboard by pressing the keys one after another.
- Lists from the keyboard: in the tab in front (Songs, Groupings or Soundfonts), Up/Down move through the rows, Page Up/Down and Home/End jump, Shift held selects as it goes, and Enter plays or opens the row. Ctrl+A and Delete work there too, not just under the pointer. Shift+Left/Right seek 30 seconds.

### Changed
- Branch builds can use online features again, one kind at a time: the Online Library, sign-in and sync, and album art and details lookup each start off and are turned on for that run only, in Preferences > Online Library, with Turn on for this run where they'd be, or with `--online scripts,sync,lookup`. Never saved, so every launch starts offline.
- Scripts now see the function keys the app doesn't use: F5, F9, F10 and F11 reach a script once they're rebound away from their commands. Escape always stays the app's.
- The player buttons' hover text shows their keyboard shortcut (Play/Pause (Space), Next (N), Fullscreen (F)...). Shortcuts no longer fire while a script control is waiting for a key to bind.

## 1.3.0 (2026-10-21)

### Added
- Edit songs' details: Song info (a song's right-click menu, or the info button with songs selected) has a Details tab with the title, artist, album artist, album, composer, genre, track, disc and year to change, and the file's own details under File. Select several songs to change them all at once: a field they differ in says Mixed, and only the fields you change are written. Edits sync with the library and never touch the files; the arrow beside an edited field goes back to what the file says, and the undo button in the Songs toolbar takes back the last save.
- Clean up (the broom in the Songs toolbar): suggestions for your songs' details. It splits several artists in one ("\"Perry Porter\"& Nujabes" at "&", ",", " x ", "feat." and "ft.") and genres ("Hip-Hop/Rap"), writes a name spelled two ways one way ("Kan R. Gao" and "Kan (Reives) Gao"), and tidies stray quotes, brackets and spacing. Apply one, change what it'll be written as first, apply them all, or dismiss the ones that are wrong ("Simon & Garfunkel"); dismissed ones stay dismissed on all your devices until you bring them back. They're made as edits, so the undo button takes them back too.
- Playback options (Song info > Options): where a song starts and stops (drag either end of the bar over the song, or type "0:30"; buttons play from the start or just before the stop to hear them), its volume up or down (a slider, -100 to +100%), skip it when shuffling, and remember where it was left (it starts there next time, on any of your devices).
- Play together: select songs in Songs and pick Play together from their menu, and shuffling plays them as one song, in that order (an album's sides, a medley, a song and its intro). Songs linked this way have a link beside their name in Songs, and Groupings has a Play together page of the sets (once there are any) to see each in order, play it, put it in another order or take songs out. Song info > Options lists the songs it plays together with, to put in another order or take one out. A song plays together with one set at most, and the sets sync with your library.
- Missing info: Preferences > Songs lists the songs each ruleset leaves out because they don't say what it splits by (songs with no album aren't in By Album), with Edit them to fill it in for them all at once in Song info. The warning button in Songs, there while any are missing, shows only those songs.
- More Songs list columns: Grouping, Comment, Bit rate and Sample rate. Grouping and Comment are read from the files' tags and can be changed in Song info, and the list can be grouped by Grouping or Sample rate. Songs already in the library are read once more for them, in the background.
- Sorting past "The": names sort past a leading The, A or An (The Beatles with the Bs) in the Songs list, smart playlists and Groupings. Preferences > Songs can turn it off.
- Sort as (Song info > Sorting): what a song's title, album, artist, album artist and composer sort as, read from the file's sort tags when it has them ("Beatles, The"). They're Songs list columns too.
- Compilations: Song info has a Compilation box (ticked already for files tagged as one). A compilation's album is by Various Artists, and By Artist files it whole under them unless it has an album artist. Clean up suggests it for albums by several artists with no album artist.
- Use composer as artist (Song info): the song's artist is its composer, for classical music filed under who wrote it.
- Artists, album artists and composers are lists, split at semicolons: a song by "Perry Porter; Nujabes" is in both artists' groups and By Artist playlists, and an album by "Uyama Hiroto; Nujabes" says "Uyama Hiroto & Nujabes", each a link to their page. A comma or "&" doesn't split them by itself, since they can be part of a name; Clean up suggests those splits instead.

## 1.2.0 (2026-10-21)

### Added
- Smart playlists: + > Smart playlist... in Playlists makes a playlist of the songs that match your rules (artist contains, year in a range, added in the last 30 days, has a tag, starred...), all of them or any, optionally limited to some songs, minutes, hours, MB or GB picked at random, by title, by album, newest... It keeps up as songs come in, the same on all your devices (random picks too: Re-seed picks again, everywhere). Edit its rules from the playlist's sliders button, or keep a copy that stays as it is. On a phone the rules can be looked at, not edited yet.
- Rulesets (Preferences > Songs): rules that make a playlist for each artist, album, genre, year, composer or tag of the songs they match. By Artist and By Album are built in, and you can make your own. They sync like your other settings.
- Groupings (View > Groupings, or the playlist button in the controls; on a phone, Playlists and each ruleset are in the menu after Songs): your playlists, then the playlists each ruleset makes, By Album, By Artist and your own, picked along the top. Playlists moved here from their own tab: a playlist opens on its page to play and edit as before, + makes one, and dropping songs on them all makes a new one of them. Smart playlists have an engine in their tile's corner, and the engine is now smart playlists' icon everywhere (it was a sparkle). Show them as a grid of tiles or a list, search them, sort them by title, size or what's newest, or play them all. Open one for its page: its art, its artist (an album's links to them), play (it plays through to its end, whatever Autoplay is set to), shuffle, star them all, find in it, and its songs under their discs or albums. Each ruleset remembers where you were (search, sort, grid or list, what's open, how far you scrolled) until you close synththing.
- Album art from the picture in the songs' files, read in the background. Anything without art gets a tile in a color of its own with its first letters: one to four of them (Preferences > Songs; four make a square).
- A playlist remembers the song it was on: the fast-forward button beside Play continues from there.
- Spellings of a name are one group: albums, artists and the Songs list's groups see past case, spacing, punctuation and symbols (and full-width letters), so "<OST>" and "OST", or "Justcore Extravaganza" and "JUSTCORE EXTRAVAGANZA", are one, shown as the spelling with mixed case (else the one most of its songs have). Preferences > Songs can name more characters to pass over.
- An album is its name's songs, whoever each is by: a soundtrack with songs by several artists, or with its album artist spelled two ways, is one album (its artist line says Various Artists when its songs' artists differ and no album artist is set), its songs in track order.
- Genres are lists: a song tagged "Avant-Garde, Electronic, Rock" (commas or semicolons) is in each of those genres, in By Genre rulesets, the Songs list's genre groups and genre rules. Genres tagged by their old ID3 numbers ("17", "(17)") show as their names (Rock).
- More Songs list columns: Disc and Size. Song names can use every field ({disc}, {size}, {imported}...), and smart playlist rules can go by file type.

### Changed
- "Imported" is "Date added" everywhere, and the File column shows the name without its extension (Type has that).

## 1.1.0 (2026-10-20)

### Added
- Starred songs: click the alien at the left of a song, in Songs or a playlist, to star it (again to unstar it). Its neon green is part of the theme.
- Only play starred songs (Preferences > Playback): shuffle, autoplay and playlists playing on go only to starred songs. A song you pick yourself still plays.
- Starred songs as a sync choice, beside songs in playlists and every song: a device can fetch your starred songs from your others too.
- Every song's details (title, artist, album, album artist, composer, genre, track, disc, year, length and size, and when it was first imported) sync with the library, so a device knows them for songs it doesn't have yet: a playlist shows their names, for one.
- On a phone, anything drawn past the side of the screen is noted in the log (Help > Log): on which page, what (text or a control) and where, so a report with its log shows what didn't fit.

### Fixed
- On a phone, Credits & licenses fits the screen (long license names in the library list are cut short instead of widening the page), and the Profiler scrolls sideways instead of growing past it.
- On a phone, more fits the screen: long group names in Songs, playlist entries, soundfonts and the song name at the bottom scroll instead of running off or being cut short (in lists, on the playing row and the one you touch); the Visualizers page, the Branch builds list, notifications and a notification's window fit the screen's width.

### Changed
- Synced data is compressed before it's sealed, so a library of several thousand songs fits.
- Playlists and Soundfonts look like the Songs list: on a phone, each row is the name over a small line of details (a playlist entry's number, length and soundfont; a soundfont's size and whether it's in use), and the soundfont in use is outlined like the playing song. Their X buttons are gone: remove from the right-click (or long-press) menu, or with Delete.
- Songs that aren't MIDI start playing almost at once: playback begins as soon as the first moment is decoded, and the rest decodes while it plays. Before, the whole file was decoded first, which took a noticeable moment on a phone.
- Song names (and column values) too long for the Songs list scroll sideways instead of staying cut off, on the playing song and the one under the pointer or your finger.
- Toasts too long for the window scroll sideways instead of running off its edges, and stay up until they have scrolled through.

## 1.0.2 (2026-10-20)

### Added
- Your devices, under the sync switch in Preferences > Online Library: the devices your songs move between, when each last synced, and Remove for one you don't use any more (a test install, a lost phone), so songs stop being sent for it. One that doesn't sync for 14 days is removed by itself; one removed comes back if it syncs again.

## 1.0.1 (2026-10-20)

### Added
- Songs go straight to your other devices that are open: streamed through the server as they're sent, kept nowhere, and of any size. Only for a device that isn't open do they wait on the server.
- Send feedback can include how smoothly the app ran over the last minute (on unless you untick it): how many frames took too long, and how long each part of the app took on average and at worst. It helps track down stutters.
- A profiler overlay: Help > Profiler (Profiler in the menu on a phone) shows how long each part of every frame takes, live, as a flame graph. It only measures while it's open.
- Frames that take too long to draw (over 16 ms, or one part over 8 ms) are noted in the log (Help > Log), with how long each part of the app took, to track down stutters.
- Songs can be grouped by tag: right-click a column header (or use the sort button on a phone) > Group by > Tag. A song with several tags shows in each of their groups, and songs without tags get an Untagged group at the bottom.

### Fixed
- Syncing a big library to a slower device no longer loses songs on the way: a device leaves songs on the server only while it has room for them, then waits for your other devices to download what's there. Before, it kept sending, and the server dropped songs nobody had downloaded yet to make room, only for them to be sent again.
- A song too big for the server waits until the device that wants it is open, instead of never moving.

### Changed
- The visualizer never holds up the rest of the app: the app no longer waits for each picture, and turns it into an image off the main thread. A slow script just draws fewer frames, so the 30 fps fallback and "Try 60 fps again" are gone. Each picture shows about a frame after the audio it was drawn from.
- Server: songs stream between devices (`/api/v1/relay/inbox/{inbox}`, `/api/v1/relay/{id}/send/{inbox}`, `/api/v1/relay/listening`), and `/api/v1/relay/room` says how much more of an identity's songs the relay holds. Relay requests are signed without their body (songs are sealed in chunks now). Apps and server need to be updated together, server first. Behind nginx, `/api/v1/relay/` needs `client_max_body_size 0`, `proxy_request_buffering off` and `proxy_buffering off` (docs/DEPLOY.md); Caddy needs nothing.

## 1.0.0 (2026-10-20)

### Added
- Tags for songs: your own labels, each with a color, shown on songs in Songs and in playlists. Right-click songs > Tags to tag them or make a new one; Tags > Edit tags... renames, recolors and deletes them. The search box finds songs by their tags too. With sync on, tags sync with your songs.
- You can see songs moving between your devices: a spinner and a count (done, of how many) above Songs, in the status bar and under the sync switch, then "Downloaded 12 songs from your other devices." once they're in. With "Show what each sync changed" on, each song shows as it arrives or goes.
- Songs shows columns: Artist, Album and Length to start with. Click a column's header to sort by it (again to turn it around), right-click a header to pick columns (album artist, composer, genre, track, year, BPM, notes, type, when it was imported, file name), or group the songs by one of them (artist, album, genre, year, type, the month imported...); click a group to fold it. Groups ignore case (mid and MID are one). Sorting by a column you don't show adds it while you do. On a phone, the sort button holds the same, and the value sorted by shows under each song's name. Columns, sorting and grouping sync with your settings.

### Changed
- Song details moved from the little i on each row to Song info, in a song's right-click menu (and in a playlist entry's), and to the i button above Songs for the selected song. They show the file's original name too.

### Fixed
- Settings sync failing with "invalid type: null, expected f32" on a device with a layout that had never been shown.

## 0.11.1 (2026-10-20)

### Fixed
- Songs move between your devices again when one of them is too big for the server: it's named in the sync error and stays where it is, and the rest still move (before, every other song waited behind it). A failed song no longer stops the others either.
- Sync turned on before updating starts syncing playlists and songs, without turning it off and on again.
- A song fetched from another device shows its details straight away, not as unreadable until a restart.
- A server too old to move songs says so, instead of the songs just never arriving.

### Changed
- Server: `relay_song_mb` is 250 by default (was 100); raise nginx's `client_max_body_size` to match. Past `relay_mb_per_identity`, the oldest songs waiting go to make room (they're sent again when wanted) instead of new ones being refused. `/api/v1/info` says it as `relay_song_mb` (0 without sync).

## 0.11.0 (2026-10-20)

### Added
- Songs come over from your other devices, through the server (encrypted on your device first, so it can't tell which songs they are): with sync on, a song in a playlist that isn't on this device is fetched from one that has it. Every song, under Songs in What this device syncs, fetches every song in your library instead, wherever it was imported. Removing a song deletes it on this device only: the others keep theirs, and this one doesn't fetch it again (Songs removed from this device, under the switch, lists them, to fetch one again). Server: `relay_song_mb` (100) and `relay_mb_per_identity` (2048) in `server.json`, and `POST /api/v1/relay/{id}`.
- Sync playlists between your devices, with your settings: the switch is now Sync settings and playlists between my devices (Playlists, under Songs in What this device syncs, turns it off on one device). A playlist renamed or changed on one device changes on the others; changed on two at once, the newer change wins. A song a device doesn't have yet shows as unavailable there, by its name. Which soundfont an entry uses stays on each device. Sync turns itself off once after this update: turn it back on.

## 0.10.2 (2026-10-20)

### Changed
- Songs is your song library now, on the desktop as on Android: synththing keeps its own copy of each song (named by its contents, so the same song is the same everywhere), and playlists name songs in it, so moving or renaming the originals never breaks one. + imports songs and the folder button a whole folder; Library downloads, the starter songs and files dropped onto a playlist go into it too. Right-click a song for Save a copy as... and Remove from library (a playlist keeps a removed song, shown as unavailable). The first launch brings in the songs from your Songs folder and changes your playlists over, leaving the folder as it was. Songs no longer browses folders on disk; a file dropped on the window still plays from where it is. Song names lose `{file_path}`, and `{file_name}` is the name the file had when it was imported.

### Removed
- Songs in the Online Library: its Songs side, downloading and publishing songs, their previews and the Downloaded songs tab. The Library is for scripts again; songs are to sync between your own devices instead. Server: `/api/v1/songs` and the `songs` setting are gone (songs already stored stay in the database, unused), and so is `synththing preview --song-start`.

## 0.10.1 (2026-10-20)

### Added
- Sync settings between your devices: Preferences > Online Library > Sync settings between my devices, on each device signed in as you. A setting changed on one changes on the others, even if one was offline at the time (if both changed it, the newer change wins). What belongs to one device stays on it: folders, layouts, the audio buffer, the mobile layout, the UI scale and updates. Settings are encrypted on your device before they're sent, with a key only your devices have. Turning it on takes the settings your other devices synced. Your own themes go along with the theme setting. What this device syncs, under it, chooses which settings each device takes part in, by category or one by one; last volume and speed can sync too, but are off by default. Show what each sync changed, under it, is for testing. Server: `"sync": true` in `server.json`, and `POST /api/v1/sync/{name}`.

### Changed
- Exported identities and sign-in codes carry the key settings sync uses, so a device signed in either way can sync.
- Your own themes are kept with the rest of the settings (`config.json`) instead of in a `themes` folder, so settings sync carries them. Themes in the old folder aren't brought over.

## 0.10.0 (2026-10-20)

### Added
- An Android app, experimental: `synththing-android-arm64.apk` on each release. A layout made for a phone, with the visualizer on top and the controls under it; songs and soundfonts are imported from the phone; playback goes on in the background, with controls in the notification and on the lock screen; and leaving the app while it plays shrinks the visualizer into a floating window (Preferences > Visualizers turns it off or picks its shape). Scripts' previews come from the Online Library, whose list opens a script's details on a page of their own, with back (or Escape) returning to the list. Updates, the changelog, the log and the credits are pages of the menu, and an update found or installed at launch opens its page. It reads the Online Library without an account: install and update scripts, but no publishing or encores. See docs/ANDROID.md.
- The mobile layout on desktop too (View > Mobile layout), to try it, or for a narrow window.
- Sign in another device as you, without moving files around: Preferences > Online Library > Sign in another device... shows a QR code and a link, and on the other computer, Sign in with a link... takes the link. The code works once, for 10 minutes, and the server passing it along only ever holds it sealed. The device that showed it says which device signed in (each one's name is set beside the buttons). Server: `POST /api/v1/pair` and the endpoints under it.
- The Android app can sign in: scan the code from Sign in another device... with the phone's camera (or use Sign in with a link... in the app), and it's you there too, with encores, reports, deleting your uploads and notifications. Publishing stays on the desktop. Server: `GET /pair` (where a link lands outside the app) and `/.well-known/assetlinks.json` (`android_fingerprints` in `server.json`).
- Moving your identity to a new key (New key..., or recovering it by email) signs out every other device signed in as you, and says so first. The others notice the next time they talk to a server, forget the old key and say they're signed out; Sign in another device... signs them in again. Server: a replaced key is refused with a 410 that names it (`replaced`).

### Changed
- The toolbars are slimmer: Restart, Fullscreen, Settings, Controls and Debug above the visualizer, the playlist's Play, New, Rename, Export and Delete, the Songs browser's Browse, Set as default and hidden-files toggle, and the editor's Format, Find and History are icon buttons now (hover one to see what it does), and each toolbar is one row that wraps when its tab is narrow.
- New script, Rename..., Restore default and Publish... moved into the script picker: New script lists the templates and examples, the sidebar's Make a copy starts a new script from any script, and the running script's card has its file's buttons and its full path.
- The editor's Apply, Wrap and text size are under its cog.
- Preferences are arranged by what they're for: Appearance (with the theme and the UI scale, which moved there from the Themes window), Playback, Songs, Visualizers, Online Library, Updates, App and Recording. In the mobile layout they're a page of their own, each section opening in its place, and back (or Escape) steps out again. Themes are edited from Appearance too (Edit themes..., in place of the synththing menu's Themes...); in the mobile layout that's a level under it, with the theme and its buttons along the top and the preview along the bottom.
- A canary build updates to canary builds unless Preferences > Updates says otherwise; before, it waited for the next release unless Canary updates was turned on.
- Song names are set under Preferences > Appearance. On Android they show on the now-playing screen and in the notification too, and {file_path} is the folder inside the song library.

### Fixed
- On Android, the keyboard works in text fields as it does in other apps: autocorrect, predictions and gesture typing.
- With a very round theme, the seek bar's filled part no longer runs past its handle.

## 0.9.0 (2026-10-19)

### Added
- Select several songs at once in Songs, the way a playlist already allows (Ctrl and Shift, Ctrl+A), and drag them onto a playlist together. The Soundfonts list selects the same way, so several can be removed at once.
- Songs are named by their tags. Preferences > Songs > Song names holds a list of patterns such as "{title} by {artist}"; the first one a song has every field of names it, and a song without them keeps its file name. Besides tags, a pattern can use {file_name}, {file_extension}, {file_path} (the folder, inside the Songs list's default folder), {length}, and for MIDI files {bpm} and {notes}. The name shows in the Songs list, playlists, the now-playing bar and the tray. Search matches both the name and the file name, and a Sort button switches the list between the two. Tags are remembered between launches.
- Text in every script shows as written instead of as boxes: Japanese, Korean and Chinese (with punctuation like 『 』), and through the fonts installed on your computer, everything else they cover (Thai, Hebrew, symbols and more). This covers song names, tags and every other list. Japanese and Korean come with the app, in Noto Sans to match the rest of the text.

### Changed
- Songs, Soundfonts and the playlist are one kind of list now and work alike: click selects, double-click plays a song, opens a folder or uses a soundfont.
- A name too long for its list is cut short with "...", and hovering it shows all of it.
- Feedback asking for something new is filed as a feature request for the developers to decide on; only bug reports go on to automatic fixes.

### Fixed
- A long script path on the Visualizer page no longer stops the page from getting narrower; it's cut short with "...", and hovering it shows all of it.
- On Linux, the Songs list stopped re-reading its folder over and over just because files in it were read.
- Right-clicking the tray icon closes the mini player as it brings the main window back, so the two aren't on screen together.
- The main window and the mini player are never on screen together: left-clicking the tray icon puts the main window away in the tray as the mini player comes up, and bringing the main window back from the taskbar closes the mini player.

## 0.8.1 (2026-10-18)

### Changed
- Feedback is filed once an hour, a batch at a time, so notes about the same thing end up in one issue instead of several.

## 0.8.0 (2026-10-18)

### Changed
- Feedback you send is sorted into synththing's issue tracker on GitHub by Claude, so it turns into a fix sooner. The issue describes it in Claude's own words, without your log or anything that identifies you; the privacy policy says so.

## 0.7.1 (2026-10-18)

### Added
- Canary updates (Preferences > General): the newest build from master, minutes after every change, and releases once they're out. For trying new things early; it can be broken. Test builds name themselves in the title bar, and their icon and wordmark have a color of their own: yellow for canary, another for each branch build.
- Branch builds (Help > Check for updates > Branch builds): try a feature before it's merged. Each installs separately, starting with a copy of your settings (take a fresh one from its Help > Check for updates), and follows its branch; your usual synththing isn't touched. Their online features are off.
- Send feedback (Help > Send feedback..., or the speech bubble at the top right): one box to say what's working, what isn't and what you wish synththing did. No account needed; the app's version and your OS go along, and its log if you tick the box. It works from branch builds too, so you can say how a feature you're trying works for you.
- More audio files play: Opus (`.opus`, and `.ogg` files holding Opus), Apple Lossless `.m4a`, AIFF, CAF, Matroska audio (`.mka`), MP2, WMA, AC3 and ADPCM WAVs. Anything synththing can't decode itself goes through ffmpeg, the same one recording uses. Their length, tags and codec show in the song info too.

### Changed
- Opening synththing while it's already running brings the running one to the front (out of the tray too) instead of starting a second copy, which would save over the first one's settings. A branch build and your usual synththing still run side by side.

### Fixed
- `.m4a` files (AAC) play; they failed with "The format of the data has not been recognized".
- Settings saved by a different build that this one can't read are no longer replaced by the defaults. Whatever can still be read is kept (a layout with a tab this build doesn't have costs just the layout), the whole file is saved beside it as `soundfonts.json.unreadable-...`, and synththing says so when it starts. The library identity's key and its rotation records are kept the same way; the key used to be replaced by a new identity.

## 0.7.0 (2026-10-09)

### Added
- A mini player (Windows): click the tray icon for a little window that stays on top, with playback, the volume, and your playlists and soundfonts. Drag it anywhere by its header; it opens where you left it. Its expand button grows it to the left with the visualizer, as tall as the window (drag its left edge for anything from tall 9:16 to wide 16:9), and a picker for switching visualizers over a softened view of the one that's running (the mouse wheel scrolls through them). Right-clicking the tray icon now brings the main window back (it opened a panel in 0.6.2: that's the mini player unpinned now).
- The bundled visualizers fit the mini player: fewer labels in FFT and Spectrogram, just the tempo in Pulse, no titles or legend in Dashboard (whose panels stack in a column when it's taller than wide), and no help line in Keyboard.
- Scripts can tell when they're in the mini player: `display_mode()` is `"mini"` there, so they can leave out detail too small to see.
- `shift_frame(dx, dy)` scrolls the kept frame, so a scrolling display draws only what's new. The Spectrogram works that way now, several times faster.
- Outlines for scripts: `rect_outline` and `circle_outline` draw just the edge, any width, blending evenly all the way round. The Disco ball's rim light is one now.
- Note helpers for scripts: `note_name(key)` gives `"C#4"`, `note_freq(key)` a key's pitch in Hz, and `freq_note(hz)` the key at a pitch.

## 0.6.2 (2026-10-08)

### Added
- synththing can keep running in the tray (Windows): closing the window hides it there, music and all, if you like. The first time you close it, it asks. Click the tray icon to bring synththing back; right-click it for a little panel with what's playing, play/pause and skip, the volume, and your playlists and soundfonts, which goes away like a menu when you click elsewhere and opens again where you left it. Preferences > General changes your answer, and Quit (synththing menu, Ctrl+Q, or the panel) always closes it completely.
- Closing while a recording or render is running asks what to do with it first: save it, discard it, or keep going (a render can also close once it's done).

## 0.6.1 (2026-10-08)

### Added
- The status line keeps a history: the button at its start shows the recent messages, newest first, with how long ago and colored like the line (red for what failed). A red dot on the button means something failed that you haven't looked at yet. "Open the full log..." goes to Help > Log, showing just these.
- synththing has an icon: in the title bar, the taskbar and on the exe itself. The menu bar's "synththing" is the new wordmark, with a thin outline on themes where its purple would be hard to see.
- synththing starts the way it was left: the same volume, soundfont and visualizer script (and loop and shuffle, as before). Each can be turned off, and the speed turned on, in Preferences > Playback.

### Changed
- Every channel can be turned off at once, for silence: the last one playing used to stay on. "All" (or turning any one back on) brings them back. Scripts' `set_channel_enabled` can now do the same.
- The audio buffer setting moved from the transport bar to Preferences > Playback, and it's remembered now (it went back to 150 ms every launch).

## 0.6.0 (2026-10-08)

### Added
- Scripts can look back at the last few seconds of sound: `history_left(seconds, [count])` and `history_right` give the samples played, oldest first, or `count` of them spread evenly, one per pixel say, so a scope or a slow trace no longer needs its own ring buffer.
- `line` takes a width: `line(x0, y0, x1, y1, color, 4)` draws a 4-pixel band with round ends, so a thick trace joins up cleanly.
- `peak_left()` and `peak_right()`: the loudest sample each frame, for peak meters and clip lights, next to `level_left`'s average loudness.
- Spectrum helpers for scripts: `fft_bin(hz)` finds a frequency's entry in a spectrum, `fft_freq` goes the other way, and `fft_band(spectrum, lo_hz, hi_hz)` gives the peak and average of a range (bass, mids, treble).
- `approach(current, target, rate)` for smoothing that's the same at any frame rate: meters and followers no longer run faster at 120 fps or slower in a 30 fps recording. The FFT, Pulse and Dashboard visualizers use it.
- Color helpers for scripts: `hsv(hue, saturation, value)` for colors around the color wheel (hue in degrees), and `mix(color1, color2, t)` for anything in between two colors.
- Scripts can tell which instrument each channel plays: `channel_program(c)` gives its program and General MIDI name (following changes partway through a song), and `channel_name(c)` the name of the track it's in. Dashboard's piano roll uses them for a legend.
- Scripts can move and clip their drawing: `translate(dx, dy)` shifts everything drawn after it, `clip(x0, y0, x1, y1)` keeps it inside a rectangle, and `push_view()` / `pop_view()` save and restore both, so a panel or widget can draw in its own coordinates without spilling out.
- A new visualizer, Dashboard: a scope, a spectrum, a piano roll and level meters in four panels, with a shake when a sound starts.
- Scripts can leave trails: `set_clear_color({r,g,b,a})` sets what each frame starts from, blended over the frame before. A translucent color fades the last frame a little each time, and `a = 0` keeps it as it was, so a script can draw only what changed.

### Changed
- Hovering a channel toggle above the visualizer says which instrument that channel is playing, and the name of its track in the file.
- The channel toggles can be colored chips that say what each channel plays ("3 · Violin"): click one to turn its channel off, and it goes grey. Preferences > Songs > "Channel toggles as chips with instrument names".
- The Waveform visualizer has a setting for how much sound it shows across the window, from a few milliseconds up to 4 seconds, a trail setting that lets old traces fade out slowly, like an old oscilloscope's screen, and a thickness setting.
- The FFT visualizer's meters hold the loudest sample, like a studio meter, instead of the highest recent level.
- The Disco visualizer's light beams are drawn as solid bands rather than bundles of thin lines: smoother, with no stripes.

### Fixed
- The FFT and Spectrogram visualizers show each frequency where it belongs: they were reading every bucket from about 43 Hz lower than its place on the scale.

## 0.5.3 (2026-10-08)

### Changed
- Scripts can play notes from the moment they start, whenever a soundfont's loaded, not only once a MIDI song is: before one is (or with an audio file), they play on General MIDI's defaults, a piano on every channel and drums on channel 9.

### Fixed
- Online Library entries can be clicked anywhere again: since 0.5.2 their text could be selected instead, which got in the way of picking them.

## 0.5.2 (2026-10-07)

### New
- Colored chips in the Online Library: each script's kind (visualizer, game, toy, example) and each song's source (original, video game, film or TV, anime, popular, classical, folk) has a color, shown as a chip in the list and the details, and as a dot in the dropdowns that pick them. They're from the same palette as the channel toggles.
- Notifications in color, by how much each asks of you: good news (encores, downloads, remixes) in pink, green and purple; things resolved in cyan and blue; heads-ups in yellow and coral; and what you need to act on (a takedown, a deletion) in red. The envelope's count takes the color of the most serious one unread, and ones you've dealt with turn grey.
- The status line is red when something failed and green when something's done.
- The playback controls are icons now (hover for what each does), with Play in green and Pause in orange.
- The seek bar is colored by the song's tempo: slow songs blue, through cyan, green, yellow and coral, to pink for fast ones, shifting as the tempo changes. While a song plays it flashes brighter on each beat; Preferences > Songs sets how far toward white (0% for not at all, 100% for white) and how long each flash lasts, a bar's first beat a little longer.

## 0.5.1 (2026-10-07)

### New
- Channel toggles in color: the toggles above the visualizer are filled with each channel's color while it's on, and outlined in it while it's off. They're the keyboard visualizer's colors (as in song previews), unless the script says which it draws each channel in (`channel_colors`).

## 0.5.0 (2026-10-07)

### Fixed
- On Windows, the app has room to read very large scripts (in the editor, or publishing one) without crashing: its main thread's stack is 16 MB, as on the threads that run scripts, instead of Windows' 1 MB.

## 0.4.9 (2026-10-07)

### Fixed
- The scripts that come with synththing (keyboard, disco, the games...) can be updated again on Windows: they were added with Windows line endings, so they never matched a version on the official server and stayed at "version 0" with nothing to update to. Copies added that way are put right by their next update check.

## 0.4.8 (2026-10-07)

### New
- Library servers can host songs (MIDI files), when their owner turns it on (`"songs": true` in `server.json`): each upload declares the poster's right to share it, says where it's from, and is checked by its notes, so the same song posted again by someone else isn't taken.
- Songs in the Online Library: a Songs side beside Scripts, for the servers that take them, with each song's credits, where it's from and the rights it's shared under. Download saves one in a Library folder beside your songs, and the new Downloaded songs tab (View menu) plays them, shows them in their folder, or deletes them.
- Publish song..., in the song browser's right-click menu: share a MIDI file on a library server that takes songs. Its title, composer and arranger are filled in from the file when it says.
- Song previews: the selected song plays its liveliest stretch on the keyboard visualizer, muted; click it to hear it with your soundfont.

### Changed
- The Script Library is the Online Library now, since it has songs too.
- The keyboard visualizer's keys keep a grand piano's shape (about 6.4 times as long as they're wide) whatever the window's, instead of always taking 28% of its height.

### Fixed
- A preview's "Loading..." (or "No preview.") space no longer overlaps what's below it in the Online Library.
- Notifications stop asking a library server that doesn't have them (one running an older version), instead of trying every half minute.

## 0.4.7 (2026-10-07)

### New
- Copyright notices on library servers: Report... has "It's my copyrighted work", a legal notice (as the US DMCA has them) that takes the script down at once. Its uploader is notified, and can dispute it (a counter-notice) or let it stand; moderators decide disputes (in Moderation's new Copyright tab), an upheld one keeping the script safe from further notices. Takedowns that stand can't simply be published again, and three of them get an identity banned.
- Notifications you haven't read stand out in the list, and once you've acted on one (disputed a notice, say), it says what you did instead of offering it again.
- Notifications from library servers: the envelope at the right of the header turns red with a count when there's news about your things (encores and installs adding up, a script hidden or back, a remix of yours, a report of yours dealt with; for moderators, new reports). Click it for the list, every server's together, and one for what can be done about it. Preferences > Library > Notifications turns it off.
- `--config-dir DIR` (or `SYNTHTHING_CONFIG_DIR`) keeps everything in a folder of its own, for trying a build without touching your real setup.

### Changed
- The Script Library searches again each time it's opened, so it's always current.
- Publishing ends with what was published and a button to open it in the Library, instead of the window just closing.

## 0.4.6 (2026-10-06)

### New
- Library servers can offer documents to read, like their EULA and privacy policy: icon buttons in the Script Library (hover for which) open them. The official server has both.
- Delete my data... (Preferences > Library) has a library server delete what it has of yours: your scripts, encores, admin rights and email. It's out of sight at once and gone for good after 30 days; until then, Restore my data puts it back. Where your identity has an email attached, a code sent to it confirms it.
- Library servers can be updated by their admins: the Moderation window's Server tab (and `synththing admin update`) says when a newer release is out and updates to it.

## 0.4.5 (2026-10-06)

### New
- Adding soundfonts takes several at once: pick as many as you like in the file dialog (or drop them on the window), and the status line says how many were added and what went wrong with any that weren't.
- The official scripts' publisher key can be replaced, should it ever get out (`synththing publisher-rotate`); the app learns the new one from the official server, so official scripts stay marked and updatable.

## 0.4.4 (2026-10-06)

### New
- A recovery email for your library identity (Preferences > Library): attach one, and if you lose your key, Recover... gets your identity back with a code sent to it. The server keeps only a hash of the address.
- New key... moves your identity to a fresh key, if the old one might have got out: your scripts, encores and admin rights follow it, and the old key stops working. Other servers catch up the next time the app talks to them.

## 0.4.3 (2026-10-05)

### New
- Encores, in the Script Library: say you liked a script (and take it back); they add up on its author's page.
- Report... in the Script Library: tell a server's moderators what's wrong with a script, pointing at the lines of its code and the sprites in it that are the problem.
- Remixes: Publish remix... (by Update, for a script installed from someone else) shares your take on it, credited to the original. A script lists its remixes, and a remix links back to what it came from (or says it was remixed from a deleted script), even on another server: following the link asks to add that server (or turn it on) if it isn't in use.
- Library servers refuse a near-copy of someone else's script (or of one that comes with synththing) unless it's published as a remix of it, and a remix with nothing changed. A copy of a bundled script is published as a remix of it by itself.
- Presets: `settings_preset(name, {...})` in a script offers named sets of setting values, picked at the top of the Settings window (with Defaults). Save your own there too, and publishing offers to add your settings to the script as a preset. highway.lua has Relaxed, Expert and Focus; settings_demo.lua shows how.
- Moderation, for a library server's admins (in the Script Library): reports with what they point at highlighted, hiding, deleting, bans (a key or an address, for a while or for good; a key's ban can follow it to the addresses it uses) and admins. `synththing admin` does the same on the server itself.

## 0.4.2 (2026-10-05)

### New
- Previews: the Script Library shows each script playing, a few looping seconds picked from the liveliest part of the starter songs (a game is seen playing itself). The server makes them after each upload.
- The script picker has a sidebar: the script under the mouse, playing, with where it's from, who made it and its description. Scripts without a preview from a library get one made here the first time they're looked at (and again after they're changed).
- Library servers refuse a script that doesn't run (it doesn't compile, or errors in its first seconds), saying why.
- `synththing preview` makes a script's preview from the command line (`--check` only checks it runs).

## 0.4.1 (2026-10-05)

### New
- Render, in the Record window: the video is made in the background, frame by frame, by its own copy of the script and the synth, with the visualizer showing its progress (and a glimpse of it) meanwhile. Every frame is drawn and the sound is exactly in step at any size, so frames never repeat, whatever the script or the encoder can manage live. A song or a whole playlist; Stop keeps what's done.
- A saved recording says how big the file is.
- The Script Library (View > Script Library): search scripts shared on library servers, install them, and publish your own. The official one is synththing.p51.nl; more can be added in Preferences > Library, and anyone can run one with `synththing serve`, directly or in Docker (`ghcr.io/dissssy/synththing`, docs/DEPLOY.md).
- Library identities: what you publish is signed with a key the app makes (no account, no email), shown as an ID like `#k3f9q2xa`. Publishing the same script again (by its slug) adds a new version, only you can delete your uploads, and clicking an author's ID lists everything they've posted. Export and import it (sealed with a passphrase) in Preferences > Library. Posting anonymously is still an option, except on servers that only take signed uploads.
- The visualizer's script row has Publish... (your scripts) or Update (scripts installed from a library): an update shows what the author changed and, separately, what you changed in your copy; changes that don't overlap can be kept. Restore original undoes your changes to an installed script.
- The bundled scripts are also on the official library, published from the repository whenever they change, so fixes and new versions arrive through Update without waiting for a release. Scripts get the newest version your app can run: each version records the oldest synththing it needs.

### Fixed
- A live recording's "frames repeating" warning blamed the script even when the encoder was the one behind, and didn't count frames skipped for the encoder at all. It now says which.

## 0.4.0 (2026-10-05)

### New
- Recording moved to synththing > Record..., a window to pick what to record (a song from the start, the one playing or any other, and for MIDI its soundfont; the playlist; or free), which script, the video's size, frame rate and quality, and for scripts that can play themselves, Auto or Manual. F9 still starts a free recording at once, and a recording's Pause and Stop stay above the visualizer.
- Scripts can take part: `recording()` says what's being recorded and whether to play themselves, and with `script_options({ record_prepare = true })` a script gets ready before each song (nothing recorded meanwhile), says `recording_ready()` to start the video and `recording_done()` to end each take. Playlists move on only once each take is over.
- `run-script --video` records prepared scripts the same way, and takes `--auto`.
- Vertical (720 x 1280, 1080 x 1920) and square recording sizes for phone-shaped videos, and Custom for any size (also `--video-size vertical`, `square` or `WIDTHxHEIGHT`).
- The Script Settings tab is gone, to leave room: Settings, Controls and Debug buttons above the visualizer each open a window laid out like Preferences. Scripts can sort their settings and controls into groups and explain them on hover: `{ group = "Movement", info = "..." }` as the last argument of `setting_*` and `input_register` (gamepad_demo and settings_demo show it).
- In Controls, each binding is a button: click to remove it, right-click to rebind it in place. + adds one and waits for its key.
- Debug has the script's variables, live: its top-level locals and its own globals, with tables opened one level at a time (50 entries, then more on request), plus its last `debug_locals()`, its log, and how long it takes to draw.
- Scripts get Lua's `coroutine` library, to spread big jobs over frames (the watchdog covers coroutines too).
- highway.lua: big songs are read and charted a bit per frame with a progress line, so the visualizer no longer freezes (a 280,000-note song that used to hit the watchdog charts in a few seconds); recordings start when the game does and end after a few seconds of results (or on leaving them), and in Auto it plays itself (the track last played, else PLAY ALL) without keeping the score, the take ending with the song. Its controls and settings are grouped.
- highway.lua: the track menu plays the song (scroll to seek, Space to pause) and SOLO (I) plays only the selected track, so you can tell which is which. GUITAR mode (G) plays it like Guitar Hero: five frets held and a strum (Up/Down, or a guitar controller's strum bar), with HOPOs and taps that can be fretted without strumming.

## 0.3.3 (2026-10-03)

### New
- An experimental Linux build on each release, `synththing-linux-x86_64`, which updates itself like the Windows one. It builds and passes every test on Ubuntu, but hasn't been played with yet: reports welcome (docs/LINUX.md).

## 0.3.2 (2026-10-03)

### New
- Mouse buttons can be bound to script actions (`"mouse_left"`, `"mouse_right"`, `"mouse_middle"`), and captured in the Controls list by clicking.
- `playback().recording`: whether the visualizer is being recorded, so a script can keep hints or overlays out of the video.
- snake.lua and keyboard.lua take a controller: the d-pad (and the left stick, in snake) steers, or moves the span and key.

## 0.3.1 (2026-10-03)

### New
- `input_value(id)` for scripts: how far an action is pressed, 0 to 1 (keys 0 or 1, triggers and stick directions how far), so analogue steering stays rebindable. gamepad_demo.lua shows it.
- Sprite Editor: line (L) and rectangle (U, Shift for filled) tools, and Flip H / Flip V, which mirror each frame of a sheet in place.

## 0.3.0 (2026-10-03)

### New
- A welcome window the first time synththing runs, offering a starter pack: two soundfonts (GeneralUser GS and TimGM6mb, downloaded in the background and ready to use) and four songs to try, arranged for synththing with each instrument on its own channel. Help > Welcome... brings it back.
- A guided tour (offered by the welcome window, and Help > Tour): it points at the real buttons one at a time, with everything else dimmed, and moves on as you try each thing: playing a song, the controls, soundfonts, visualizers, channels, playlists, a soundfont for one song, fullscreen, and a game.
- Themes (synththing > Themes..., a window of its own that stays on top while you look around the app): Dark (the new default), Light, Frutiger Aero and Programmer art (egui's own look). Duplicate one to make your own: every color, the corner roundness, borders and shadows, changed live. The UI scale is there too, and Ctrl + / Ctrl - / Ctrl 0 change it anywhere.
- A What's new window after an update, listing what changed since the version you had; Help > Changelog... shows every version.

### Changed
- The File menu is now the synththing menu (Preferences, Themes, Quit).
- Preferences is organized into categories (General, Songs, Loading, Scripts, Recording, Experimental), one line per setting; the longer explanations show on hover, wherever there's an (i).
- Only MIDI files are listed as songs by default; Preferences > Songs > "Show audio files" lists MP3, WAV and the rest too (notes-based features don't apply to them).
- The Listening layout (the first one you see) has the songs and soundfonts on the left and the visualizer on the right. Playlists are a View menu click away (the tour opens them).

## 0.2.2 (2026-10-03)

### New
- Visualizer scripts run on their own thread: a slow or stuck script no longer freezes the window, menus or playback. When a frame takes over a second, a notice in the visualizer's corner says so, with a Stop button.
- A watchdog stops a script whose code runs for over 10 seconds without finishing (an endless loop, say), with an error saying so. Restart (F5) or saving a fix runs it again.
- A warning before playing a very large MIDI file (over 100,000 notes), with "don't warn me again"; such files get a red ! in the song lists.
- Script logs can go to the app's log (Help > Log...): a Preferences option for all scripts, `script_options({ app_log = true })` for one script, or `log_app(message)` for single messages.
- `synththing --console` prints the app's log to the terminal as it runs.

### Changed
- Picking another script, applying an edit or restarting stops a script that's been busy for over a second first, instead of waiting for it.

## 0.2.1 (2026-10-03)

### New
- Game controllers: buttons, the d-pad, triggers and stick directions can be bound to a script's actions like keys, as defaults or in the Controls list. `pad_axis()` reads sticks and triggers directly, and `gamepads()` lists what's connected.
- gamepad_demo.lua (an example): a drawn controller lighting up as yours is used.
- An updated highway.lua.

### Changed
- The whole Script Settings tab scrolls, so a long Controls list no longer squeezes the rest.

## 0.2.0 (2026-10-03)

### New
- Scripts can drive playback through the current playlist: `playlist()`, `play_track`, `next_track`, `previous_track`, `set_speed`, `set_loop` and `set_shuffle`. Only songs already in the playlist; volume stays yours.
- `script_options({ start_paused = true })`: songs load paused while that script runs, for games with their own start button. `playback().song_loads` counts every load, the same song again included.
- highway.lua, a Guitar Hero style game charted from any song.
- player.lua template: a mouse-driven player drawn by a script.
- Bundled scripts are grouped into visualizers, games, templates and examples. New visualizers and games arrive with updates; ones you deleted stay deleted.

### Changed
- game.lua is now note_runner.lua.

### Fixed
- Muting or unmuting a channel no longer skips the song (and the visuals) forward.
- A script reading the new song's notes as it loaded could get the previous song's length.

## 0.1.9 (2026-10-03)

### New
- Record the visualizer to video (MP4 with sound): this song, this playlist, or until you stop, at 720p to 4K and 30 or 60 fps, in standard, sharp or lossless quality. F9 starts and stops, F10 pauses. ffmpeg is downloaded on first use. Also from the command line: `run-script --video`.
- The script editor got line numbers, auto-indent, bracket and quote pairing, comment toggling (Ctrl+/), find and replace (Ctrl+F, Ctrl+H), a choice of when edits apply, and a history of earlier versions to restore.
- The editor understands Lua: problems underlined as you type (unknown names, unused locals, accidental globals), completions, signature help, go to definition (F12), an outline, and Format (Shift+Alt+F).
- Color swatches in the editor, with a picker, and links from function names into the reference.
- A Sprite Editor tab: draw a script's sprites and sprite sheets with pencil, fill and picker, and edit their palettes; changes are written back into the script.
- An Insert menu of snippets: color tables, settings, controls, a text field, sequences, a new sprite, and more.
- Layouts: built-in ones (Listening, Watching, Script writing, Sprite editing) and your own saved by name, under View > Layout. A layout keeps your changes, and Reset puts a built-in one back.
- Sprites can be recolored per draw (`palette` swaps, `tint`), and `playback()` has `song_name`, `song_path` and `song_id`.
- The game example script (now note_runner.lua), a platformer whose level is the music.

### Changed
- Visuals line up with what you hear at any audio buffer size, and notes a script plays show up in the waveform, spectrum and levels.

### Fixed
- Audio right after a seek could be dropped, and a song was marked finished slightly before its end was heard.

## 0.1.8 (2026-10-02)

### New
- Sprites for scripts: palette-indexed images, scaled and flipped, and sprite sheets.
- Rebindable controls: scripts register actions with default keys, and the Controls list in Script Settings rebinds them.
- Typing spans for text input in scripts, and a terminal.lua template.
- Scripts can play notes on the song's instruments (`play_note`, `note_on`, sequences). keyboard.lua lets you play along with A to L.
- A render-time readout in Script Settings; a script too slow for 60 fps drops to 30 fps.
- `run-script --screenshot` saves the last frame as a PNG.
- The disco example visualizer.

### Changed
- snake, keyboard, fft and spectrogram use the new features, and pulse.lua is new.
- `active_notes()` includes notes the script plays, marked as such.

## 0.1.7 (2026-10-02)

### New
- Song lengths in the Songs browser and playlists, a playlist total, and an info window per song (tracks, tempo, channels, tags and more).
- Playlists: multi-select, dragging folders in, and .m3u import and export.
- A README, and synththing is licensed under the WTFPL.

## 0.1.6 (2026-10-02)

### New
- Musical timing for scripts: `beat()`, `bar()`, `tempo()`, `time_signature()` and `time_at_beat()`.
- Audio levels and onset (beat) detection for scripts.
- Filled shapes: `circle()`, `triangle()` and `polygon()`.

## 0.1.5 (2026-10-02)

### New
- Pixel text for scripts (the Monogram font): `text()` and `text_size()`.
- Help > Credits & licenses.
- `synththing run-script`: test a script without a window, from the command line.

## 0.1.4 (2026-10-02)

### New
- `notes_between()`: every note in a stretch of the song, with start and end times.
- Scripts can pause and seek, and save their own data (`store_get`, `store_set`).
- `FRAME` and `TIME`, and `playback().generation` to notice seeks and loops.

## 0.1.3 (2026-10-02)

### New
- Loop and Shuffle are remembered between runs.
- The line a script error points at is underlined, with a Go to line button.
- Rename scripts, settings included.
- The Songs and scripts folders refresh by themselves when files change, and a script edited elsewhere reloads.

## 0.1.2 (2026-10-02)

### New
- An app log (Help > Log...), also written to a file, so problems in release builds can be looked into.
- The scripting reference was rewritten and is easier to read.

## 0.1.1 (2026-10-02)

The first release: a MIDI and audio player with soundfonts, playlists, a dockable tab layout, Lua-scripted visualizers with a script editor, mouse and keyboard input for scripts, a dedicated fullscreen visualizer, background loading, and updates from GitHub.
