### Added
- Songs: a new Upgraded date (a column, a smart playlist rule, and `upgraded:` in search) says when a merged song's better copy came in.

### Changed
- Clean up: merging duplicates now carries their play and skip counts and when they were last played onto the copy kept, along with lyrics kept for them, the LRCLIB lyrics and album art picked for their match, and their places in the queue. Upgrading a song to a better copy no longer starts its counts from nothing, and it keeps the older copy's Date added.

### Fixed
- Play counts of songs removed from every device are now cleared from sync too, instead of coming back with the next sync.
