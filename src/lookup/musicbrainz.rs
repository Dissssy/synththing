//! Asking MusicBrainz for an album's releases: a search by its name and
//! artist, then the track lists of the few that might be it. Requests are
//! paced to one a second, as MusicBrainz asks. What it answers is kept as
//! it came (`Cache`, in the config folder's `musicbrainz`) for six months,
//! so looking an album up again, or its details later, needn't ask again.
//! The pace is kept across every client (the lookup's and the wishlist's
//! searches), since MusicBrainz counts what this computer asks.

use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime};

use anyhow::{Context, Result};
use musicbrainz_rs::MusicBrainzClient;
use musicbrainz_rs::entity::artist::Artist as ArtistEntity;
use musicbrainz_rs::entity::artist_credit::ArtistCredit;
use musicbrainz_rs::entity::genre::Genre;
use musicbrainz_rs::entity::recording::Recording;
use musicbrainz_rs::entity::release::{Release as Entity, ReleaseStatus};
use musicbrainz_rs::entity::relations::RelationContent;
use musicbrainz_rs::entity::release_group::{ReleaseGroup, ReleaseGroupPrimaryType, ReleaseGroupSecondaryType};
use musicbrainz_rs::APIPath;
use musicbrainz_rs::entity::search::Searchable;
use musicbrainz_rs::entity::BrowseResult;
use musicbrainz_rs::prelude::*;
use serde::Serialize;
use serde::de::DeserializeOwned;
use sha2::Digest;

use super::Outcome;
use super::artists::Artist;
use super::matching::{self, Album, ArtistAlbum, Credit, Hit, HitRelease, Release, Track};
use crate::wishlist::{Kind, Wish};

/// How many of an artist's albums are asked for at a time, and at most.
const PAGE: u8 = 100;
const DISCOGRAPHY: usize = 500;
/// How many releases of an album are looked at, to wish for it.
const EDITIONS: u8 = 25;
/// How many search hits are looked at.
const HITS: u8 = 10;
/// How many releases' track lists are fetched at most, for one album.
const FETCHED: usize = 4;
/// How many recordings a song might be are shown to pick from.
const CANDIDATES: usize = 8;
/// The least time between two requests.
const PACE: Duration = Duration::from_millis(1100);
/// How long an answer is kept before it's asked for again.
const KEPT: Duration = Duration::from_secs(182 * 24 * 60 * 60);
/// When the last request went, from any client.
static LAST: Mutex<Option<Instant>> = Mutex::new(None);

/// MusicBrainz's answers, each in a file of its own: releases by id,
/// searches by a hash of the query.
struct Cache {
    dir: Option<PathBuf>,
}

impl Cache {
    fn path(&self, kind: &str, name: &str) -> Option<PathBuf> {
        Some(self.dir.as_ref()?.join(kind).join(format!("{name}.json")))
    }

    /// What's kept under `name`, if it's younger than `KEPT`.
    fn get<T: DeserializeOwned>(&self, kind: &str, name: &str) -> Option<T> {
        let path = self.path(kind, name)?;
        let modified = std::fs::metadata(&path).and_then(|m| m.modified()).ok()?;
        if SystemTime::now().duration_since(modified).unwrap_or_default() > KEPT {
            return None;
        }
        self.get_any(kind, name)
    }

    /// What's kept under `name`, however old.
    fn get_any<T: DeserializeOwned>(&self, kind: &str, name: &str) -> Option<T> {
        serde_json::from_slice(&std::fs::read(self.path(kind, name)?).ok()?).ok()
    }

    fn put<T: Serialize>(&self, kind: &str, name: &str, value: &T) {
        let Some(path) = self.path(kind, name) else { return };
        let written = serde_json::to_vec(value)
            .map_err(std::io::Error::other)
            .and_then(|bytes| std::fs::create_dir_all(path.parent().expect("in a folder")).and_then(|()| std::fs::write(&path, bytes)));
        if let Err(e) = written {
            log::warn!("couldn't keep {}: {e}", path.display());
        }
    }
}

pub struct MusicBrainz {
    client: MusicBrainzClient,
    cache: Cache,
}

fn cache() -> Cache {
    Cache { dir: crate::config::config_dir().ok().map(|d| d.join("musicbrainz")) }
}

/// The release `id` as it was kept, if it was (however long ago: it's
/// asked for again when its match is refreshed, `lookup::REFRESH`).
pub fn kept_release(id: &str) -> Option<Release> {
    cache().get_any::<Entity>("release", id).map(|e| converted(&e))
}

/// The albums of the artist `id` as they were kept, if they were.
pub fn kept_discography(id: &str) -> Option<Vec<ArtistAlbum>> {
    cache().get_any::<Vec<ReleaseGroup>>("discography", id).map(|groups| discography(&groups))
}

/// The artist `id` as they were kept, if they were.
pub fn kept_artist(id: &str) -> Option<Artist> {
    cache().get_any::<ArtistEntity>("artist", id).map(|a| artist(&a))
}

impl MusicBrainz {
    pub fn new() -> Self {
        let agent = format!("synththing/{} ( https://github.com/Dissssy/synththing )", crate::build_info::VERSION);
        Self { client: MusicBrainzClient::new(&agent), cache: cache() }
    }

    fn wait_turn(&mut self) {
        // (Held while waiting: the next client waits its turn after this.)
        let mut last = LAST.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(last) = *last {
            std::thread::sleep(PACE.saturating_sub(last.elapsed()));
        }
        *last = Some(Instant::now());
    }

    /// The hits of a search for `query` (Lucene), asked now. A failure is
    /// logged, with the query, as well as returned.
    fn ask<T: Search + Searchable + APIPath + DeserializeOwned + Clone + Sync>(&mut self, query: &str) -> Result<Vec<T>> {
        match T::search(sent(query)).limit(HITS).execute_with_client(&self.client) {
            Ok(found) => Ok(found.entities),
            Err(e) => {
                log::warn!("couldn't search MusicBrainz for {query:?}: {e}");
                Err(e).context("searching MusicBrainz")
            }
        }
    }

    /// The hits of a search for `query`: kept, unless `fresh`.
    fn search(&mut self, query: String, fresh: bool) -> Result<Vec<Entity>> {
        let name = crate::library::hex(&sha2::Sha256::digest(query.as_bytes())[..16]);
        if !fresh && let Some(hits) = self.cache.get::<Vec<Entity>>("search", &name) {
            return Ok(hits);
        }
        self.wait_turn();
        let found: Vec<Entity> = self.ask(&query)?;
        self.cache.put("search", &name, &found);
        Ok(found)
    }

    /// The hits of a search for recordings by `query`: kept, unless
    /// `fresh`.
    fn search_recordings(&mut self, query: String, fresh: bool) -> Result<Vec<Recording>> {
        let name = crate::library::hex(&sha2::Sha256::digest(query.as_bytes())[..16]);
        if !fresh && let Some(hits) = self.cache.get::<Vec<Recording>>("recording-search", &name) {
            return Ok(hits);
        }
        self.wait_turn();
        let found: Vec<Recording> = self.ask(&query)?;
        self.cache.put("recording-search", &name, &found);
        Ok(found)
    }

    /// What a song on no album (`album`'s one song) is
    /// (`matching::pick_recording`): a track of the release it's surely
    /// on, or, if it's only on compilations, those it might be put on.
    pub fn recording(&mut self, album: &Album, fresh: bool) -> Result<Outcome> {
        let song = &album.songs[0];
        let Some(artist) = &song.artist else { return Ok(Outcome::NotFound) };
        let query = format!("recording:{} AND artist:{}", quoted(&song.title), quoted(matching::first_name(artist)));
        let hits: Vec<Hit> = self
            .search_recordings(query, fresh)?
            .iter()
            .map(hit)
            .map(|mut h| {
                h.releases.retain(|r| !album.rejected.contains(&r.id));
                h
            })
            .collect();
        let picked = matching::pick_recording(song, &hits);
        match picked.first() {
            None => Ok(Outcome::NotFound),
            Some((i, first)) if first.kind != matching::COMPILATION => {
                let release = converted(&self.release(&first.id, fresh)?);
                Ok(match release.tracks.iter().position(|t| t.recording.as_deref() == Some(hits[*i].recording.as_str())) {
                    Some(track) => Outcome::Matched(Box::new(release), vec![Some(track)]),
                    None => Outcome::NotFound,
                })
            }
            Some(_) => Ok(Outcome::Unsure(picked.iter().take(FETCHED).map(|(_, r)| self.release(&r.id, fresh).map(|e| converted(&e))).collect::<Result<_>>()?)),
        }
    }

    /// What `song` might be, found by `query` (words, as the wishlist's
    /// search box takes them), the likeliest first
    /// (`matching::candidates`): asked anew, for a person to pick from.
    pub fn candidates(&mut self, song: &matching::Song, query: &str) -> Result<Vec<matching::Candidate>> {
        let Some(query) = Query::Words(query.to_string()).lucene(&["recording"], &["artist"]) else {
            return Ok(Vec::new());
        };
        let hits: Vec<Hit> = self.search_recordings(query, true)?.iter().map(hit).collect();
        Ok(matching::candidates(song, &hits, CANDIDATES))
    }

    /// Albums named like `query` or by an artist named like it, for the
    /// wishlist: one wish for each album (release group), from its first
    /// official release found (else its first).
    pub fn find_albums(&mut self, query: &Query) -> Result<Vec<Wish>> {
        let Some(query) = query.lucene(&["release"], &["artist"]) else {
            return Ok(Vec::new());
        };
        let hits = self.search(query, false)?;
        Ok(album_wishes(&hits))
    }

    /// Songs named like `query` or by an artist named like it, for the
    /// wishlist.
    pub fn find_songs(&mut self, query: &Query) -> Result<Vec<Wish>> {
        let Some(query) = query.lucene(&["recording"], &["artist"]) else {
            return Ok(Vec::new());
        };
        Ok(self.search_recordings(query, false)?.iter().map(song_wish).collect())
    }

    /// Artists named like `query`, for the wishlist: a wish to watch each.
    pub fn find_artists(&mut self, query: &Query) -> Result<Vec<Wish>> {
        let Some(query) = query.lucene(&["artist", "alias"], &[]) else {
            return Ok(Vec::new());
        };
        let name = crate::library::hex(&sha2::Sha256::digest(query.as_bytes())[..16]);
        let hits = match self.cache.get::<Vec<ArtistEntity>>("artist-search", &name) {
            Some(hits) => hits,
            None => {
                self.wait_turn();
                let found: Vec<ArtistEntity> = self.ask(&query)?;
                self.cache.put("artist-search", &name, &found);
                found
            }
        };
        Ok(hits.iter().map(artist_wish).collect())
    }

    /// The albums of the artist `id` as MusicBrainz has them now (and
    /// kept).
    pub fn discography(&mut self, id: &str) -> Result<Vec<ArtistAlbum>> {
        let mut groups: Vec<ReleaseGroup> = Vec::new();
        loop {
            self.wait_turn();
            let page: BrowseResult<ReleaseGroup> = ReleaseGroup::browse()
                .by_artist(id)
                .limit(PAGE)
                .offset(groups.len() as u16)
                .execute_with_client(&self.client)
                .with_context(|| format!("fetching the albums of artist {id}"))?;
            let more = !page.entities.is_empty();
            groups.extend(page.entities);
            if !more || groups.len() >= page.count.max(0) as usize || groups.len() >= DISCOGRAPHY {
                break;
            }
        }
        self.cache.put("discography", id, &groups);
        Ok(discography(&groups))
    }

    /// A wish for the album (release group) `group`, and the release it's
    /// from, with its tracks: its first official release (else its first).
    /// Each of its releases is kept.
    pub fn album(&mut self, group: &str) -> Result<(Wish, Release)> {
        self.wait_turn();
        let found: BrowseResult<Entity> = Entity::browse()
            .by_release_group(group)
            .with_recordings()
            .with_artist_credits()
            .with_release_groups()
            .limit(EDITIONS)
            .execute_with_client(&self.client)
            .with_context(|| format!("fetching the releases of album {group}"))?;
        for release in &found.entities {
            self.cache.put("release", &release.id, release);
        }
        let wish = album_wishes(&found.entities).into_iter().next().with_context(|| format!("album {group} has no releases"))?;
        let release = found.entities.iter().find(|r| wish.release.as_deref() == Some(r.id.as_str())).map(converted).unwrap_or_default();
        Ok((wish, release))
    }

    /// The release `id` as MusicBrainz has it now (and kept).
    pub fn fresh_release(&mut self, id: &str) -> Result<Release> {
        Ok(converted(&self.release(id, true)?))
    }

    /// The artist `id`, with their aliases (and kept).
    pub fn artist(&mut self, id: &str) -> Result<Artist> {
        self.wait_turn();
        let entity = ArtistEntity::fetch().id(id).with_aliases().execute_with_client(&self.client).with_context(|| format!("fetching artist {id}"))?;
        self.cache.put("artist", id, &entity);
        Ok(artist(&entity))
    }

    /// The release `id`, as kept if it was, else asked for (and kept).
    pub fn kept_or_fetched_release(&mut self, id: &str) -> Result<Release> {
        Ok(converted(&self.release(id, false)?))
    }

    /// The Wikidata item (its Q-id) the artist `id` links to, if any:
    /// kept, as their links rarely change.
    pub fn wikidata(&mut self, id: &str) -> Result<Option<String>> {
        let entity = match self.cache.get::<ArtistEntity>("artist-links", id) {
            Some(entity) => entity,
            None => {
                self.wait_turn();
                let entity = ArtistEntity::fetch().id(id).with_url_relations().execute_with_client(&self.client).with_context(|| format!("fetching artist {id}'s links"))?;
                self.cache.put("artist-links", id, &entity);
                entity
            }
        };
        Ok(entity.relations.iter().flatten().find_map(|relation| match &relation.content {
            RelationContent::Url(url) if relation.relation_type == "wikidata" => url.resource.rsplit('/').next().map(str::to_string),
            _ => None,
        }))
    }

    /// The release `id`, with its tracks and genres: kept, unless `fresh`.
    fn release(&mut self, id: &str, fresh: bool) -> Result<Entity> {
        if !fresh && let Some(release) = self.cache.get::<Entity>("release", id) {
            return Ok(release);
        }
        self.wait_turn();
        let release = Entity::fetch()
            .id(id)
            .with_recordings()
            .with_artist_credits()
            .with_release_groups()
            .with_genres()
            .execute_with_client(&self.client)
            .with_context(|| format!("fetching release {id}"))?;
        self.cache.put("release", id, &release);
        Ok(release)
    }

    /// The releases (by id) recordings named `title` are on, by
    /// anyone: for a song on no album and by nobody (`matching::By::Titles`).
    pub fn title_releases(&mut self, title: &str) -> Result<Vec<String>> {
        let mut ids = Vec::new();
        for hit in self.search_recordings(format!("recording:{}", quoted(title)), false)?.iter().map(hit) {
            if matching::similar(title, &hit.title) >= 0.9 {
                ids.extend(hit.releases.into_iter().map(|r| r.id));
            }
        }
        ids.sort();
        ids.dedup();
        Ok(ids)
    }

    /// The releases that might be `album`, with their tracks: the search's
    /// hits that are named like it, those most like it first. Asked for
    /// again if `fresh`, else from what's kept where it can be.
    pub fn releases(&mut self, album: &Album, fresh: bool) -> Result<Vec<Release>> {
        let name = format!("release:{}", quoted(&matching::search_name(&album.name)));
        let named_like =
            |hits: Vec<Entity>| -> Vec<Release> { hits.iter().map(converted).filter(|r| matching::similar_album(&album.name, &r.title) >= 0.85).collect() };
        let mut hits = Vec::new();
        if let Some(artist) = &album.artist {
            hits = named_like(self.search(format!("{name} AND artist:{}", quoted(matching::first_name(artist))), fresh)?);
        }
        // (Credited otherwise there, or a compilation: by its name alone.)
        if hits.is_empty() {
            hits = named_like(self.search(name, fresh)?);
        }
        // Named a little otherwise ("Music Records - Masta" for "Music
        // Record: Masta"): by its words.
        if hits.is_empty() {
            let words: Vec<String> =
                matching::search_name(&album.name).split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_lowercase).collect();
            if words.len() > 1 {
                hits = named_like(self.search(format!("release:({})", words.join(" ")), fresh)?);
            }
        }
        // The ones with as many tracks as it has songs or more first.
        let songs = album.distinct_songs();
        hits.sort_by_key(|r| r.tracks.len() < songs);
        let mut fetched = Vec::new();
        for hit in hits.into_iter().filter(|r| !album.rejected.contains(&r.id)).take(FETCHED) {
            let full = self.release(&hit.id, fresh)?;
            let full = converted(&full);
            let fits = matching::fit(album, &full).complete();
            fetched.push(full);
            // One that fits every song: editions of other albums are only
            // worth a look if they'd fit as well.
            if fits && fetched.len() >= 2 {
                break;
            }
        }
        Ok(fetched)
    }
}

/// A wishlist search's text.
#[derive(Clone, Debug)]
pub enum Query {
    /// Words and "quoted phrases", and `artist:` marking those only of the
    /// artist's name.
    Words(String),
    /// MusicBrainz's own search syntax, sent as it is.
    Advanced(String),
}

impl Query {
    /// The Lucene query for it (none: nothing to search for), with
    /// `Asked::query`'s fields.
    fn lucene(&self, names: &[&str], artists: &[&str]) -> Option<String> {
        match self {
            Query::Words(text) => Some(Asked::parse(text)).filter(|a| !a.is_empty()).map(|a| a.query(names, artists)),
            Query::Advanced(text) => Some(text.trim().to_string()).filter(|t| !t.is_empty()),
        }
    }
}

/// What a wishlist search asks for: words and "quoted phrases", each in a
/// name or its artist's, and those marked `artist:` only in the artist's.
#[derive(Debug, Default, PartialEq)]
struct Asked {
    /// Each a Lucene term: an escaped word or a quoted phrase.
    anywhere: Vec<String>,
    by: Vec<String>,
    /// Whether any is a phrase or marked `artist:`: asked precisely.
    precise: bool,
}

impl Asked {
    fn parse(text: &str) -> Self {
        let mut asked = Asked::default();
        let mut rest = text.trim_start();
        while !rest.is_empty() {
            let by = rest.get(..7).is_some_and(|key| key.eq_ignore_ascii_case("artist:"));
            if by {
                rest = &rest[7..];
            }
            let (term, phrase) = match rest.strip_prefix('"') {
                Some(after) => {
                    let end = after.find('"').unwrap_or(after.len());
                    rest = after.get(end + 1..).unwrap_or("");
                    (after[..end].trim(), true)
                }
                None => {
                    let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
                    let word = &rest[..end];
                    rest = &rest[end..];
                    (word, false)
                }
            };
            rest = rest.trim_start();
            let term = if phrase { (!term.is_empty()).then(|| quoted(term)) } else { lucene_word(term) };
            if let Some(term) = term {
                asked.precise |= phrase || by;
                if by { &mut asked.by } else { &mut asked.anywhere }.push(term);
            }
        }
        asked
    }

    fn is_empty(&self) -> bool {
        self.anywhere.is_empty() && self.by.is_empty()
    }

    /// The Lucene query for it, where `names` are the fields of what's
    /// searched for and `artists` those of its artist (none: `artist:`
    /// terms are looked for in `names`). Every term must be in one of
    /// them; asked loosely, hits with only some of the words come after.
    fn query(&self, names: &[&str], artists: &[&str]) -> String {
        let artists = if artists.is_empty() { names } else { artists };
        let all: Vec<&str> = names.iter().chain(artists).copied().collect();
        let any_of = |fields: &[&str], term: &str| fields.iter().map(|f| format!("{f}:{term}")).collect::<Vec<_>>().join(" OR ");
        let every: Vec<String> =
            self.anywhere.iter().map(|t| format!("({})", any_of(&all, t))).chain(self.by.iter().map(|t| format!("({})", any_of(artists, t)))).collect();
        let every = every.join(" AND ");
        if self.precise {
            return every;
        }
        let words = self.anywhere.join(" ");
        let some = all.iter().map(|f| format!("{f}:({words})")).collect::<Vec<_>>().join(" OR ");
        format!("({every})^4 OR {some}")
    }
}

/// `word` escaped for Lucene (an operator taken as a word), if anything's
/// left of it.
fn lucene_word(word: &str) -> Option<String> {
    if word.is_empty() || matches!(word, "AND" | "OR" | "NOT") {
        return None;
    }
    Some(word.chars().fold(String::new(), |mut out, c| {
        if "+-&|!(){}[]^\"~*?:\\/".contains(c) {
            out.push('\\');
        }
        out.push(c);
        out
    }))
}

/// A date's year ("2005" of "2005-11-11").
fn year(date: &str) -> Option<String> {
    let year = date.split('-').next()?;
    (!year.is_empty()).then(|| year.to_string())
}

fn primary_type(kind: Option<&ReleaseGroupPrimaryType>) -> Option<String> {
    Some(match kind? {
        ReleaseGroupPrimaryType::Album => "Album",
        ReleaseGroupPrimaryType::Single => "Single",
        ReleaseGroupPrimaryType::Ep => "EP",
        ReleaseGroupPrimaryType::Broadcast => "Broadcast",
        _ => "Other",
    }
    .to_string())
}

/// The albums (release groups) search hits are of, in the order they were
/// found, each as a wish for it.
fn album_wishes(hits: &[Entity]) -> Vec<Wish> {
    let mut wishes: Vec<(bool, Wish)> = Vec::new();
    for hit in hits {
        let release = converted(hit);
        let Some(group) = release.group.clone() else { continue };
        let wish = Wish {
            title: release.title.clone(),
            artist: Some(release.artist.clone()).filter(|a| !a.is_empty()),
            year: release.first_released.as_deref().or(release.date.as_deref()).and_then(year),
            musicbrainz: Some(group.clone()),
            release: Some(release.id.clone()),
            release_type: primary_type(hit.release_group.as_ref().and_then(|g| g.primary_type.as_ref())),
            tracks: release.tracks.len() as u32,
            ..Wish::new(Kind::Album, "")
        };
        match wishes.iter_mut().find(|(_, w)| w.musicbrainz.as_deref() == Some(group.as_str())) {
            // (A later official release over an unofficial one.)
            Some((official, kept)) if !*official && release.official => *kept = wish,
            Some(_) => {}
            None => wishes.push((release.official, wish)),
        }
    }
    wishes.into_iter().map(|(_, w)| w).collect()
}

/// An artist a search found, as a wish to watch them.
fn artist_wish(entity: &ArtistEntity) -> Wish {
    let mut wish = Wish { musicbrainz: Some(entity.id.clone()), ..Wish::new(Kind::Artist, &entity.name) };
    if !entity.disambiguation.is_empty() {
        wish.artist = Some(entity.disambiguation.clone());
    }
    wish
}

/// An artist's albums, as browsed, oldest first.
fn discography(groups: &[ReleaseGroup]) -> Vec<ArtistAlbum> {
    let mut albums: Vec<ArtistAlbum> = groups
        .iter()
        .map(|g| ArtistAlbum { id: g.id.clone(), title: g.title.clone(), year: g.first_release_date.as_ref().and_then(|d| year(&d.0)), kind: album_kind(g) })
        .collect();
    albums.sort_by(|a, b| (a.year.is_none(), &a.year, &a.title).cmp(&(b.year.is_none(), &b.year, &b.title)));
    albums
}

/// What kind of album a release group is, as the wishlist counts them:
/// a compilation or live one before what it is otherwise, and a remix,
/// a mixtape, a demo, spoken word and the like as Other. (A soundtrack is
/// what it is otherwise.)
fn album_kind(group: &ReleaseGroup) -> &'static str {
    use ReleaseGroupSecondaryType as Secondary;
    let secondary = &group.secondary_types;
    if secondary.contains(&Secondary::Compilation) {
        return "Compilation";
    }
    if secondary.contains(&Secondary::Live) {
        return "Live";
    }
    if secondary.iter().any(|t| *t != Secondary::Soundtrack) {
        return "Other";
    }
    match group.primary_type {
        Some(ReleaseGroupPrimaryType::Album) => "Album",
        Some(ReleaseGroupPrimaryType::Ep) => "EP",
        Some(ReleaseGroupPrimaryType::Single) => "Single",
        _ => "Other",
    }
}

/// A recording a search found, as a wish for it: its cover from the first
/// album it's on.
fn song_wish(recording: &Recording) -> Wish {
    let hit = hit(recording);
    let on = hit.releases.iter().filter(|r| r.official).min_by_key(|r| r.kind).or(hit.releases.first());
    Wish {
        title: recording.title.clone(),
        artist: recording.artist_credit.as_deref().map(credit).filter(|a| !a.is_empty()),
        year: recording.first_release_date.as_ref().and_then(|d| year(&d.0)),
        musicbrainz: Some(recording.id.clone()),
        release: on.map(|r| r.id.clone()),
        ..Wish::new(Kind::Song, "")
    }
}

/// `query` as sent: percent-encoded for the URL beforehand, since the
/// client's own encoding leaves `&`, `+` and `%` as they are (so "Simon &
/// Garfunkel" would end the query at the `&`). What's encoded here it
/// leaves alone.
fn sent(query: &str) -> String {
    const SENT: &percent_encoding::AsciiSet = &percent_encoding::NON_ALPHANUMERIC.remove(b'-').remove(b'.').remove(b'_').remove(b'~');
    percent_encoding::utf8_percent_encode(query, SENT).to_string()
}

/// `text` as a Lucene phrase.
fn quoted(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

/// MusicBrainz's Various Artists.
pub const VARIOUS_ARTISTS: &str = "89ad4ac3-39f7-470e-963a-56509c546377";

fn artist(entity: &ArtistEntity) -> Artist {
    Artist { id: entity.id.clone(), name: entity.name.clone(), aliases: entity.aliases.iter().flatten().map(|a| a.name.clone()).collect() }
}

/// A credit as it reads: each name, then its join phrase.
fn credit(credits: &[ArtistCredit]) -> String {
    credits.iter().map(|c| format!("{}{}", c.name, c.joinphrase.as_deref().unwrap_or(""))).collect()
}

/// Each artist credited.
fn credits(credits: &[ArtistCredit]) -> Vec<Credit> {
    credits
        .iter()
        .map(|c| Credit { id: c.artist.id.clone(), credited: c.name.clone(), name: c.artist.name.clone(), sort: c.artist.sort_name.clone() })
        .collect()
}

/// A recording a search found, as matching sees it.
fn hit(recording: &Recording) -> Hit {
    let releases = recording
        .releases
        .iter()
        .flatten()
        .map(|r| {
            let group = r.release_group.as_ref();
            let compilation = group.is_some_and(|g| g.secondary_types.contains(&ReleaseGroupSecondaryType::Compilation))
                || r.artist_credit.iter().flatten().any(|c| c.artist.id == VARIOUS_ARTISTS);
            let kind = match group.and_then(|g| g.primary_type.as_ref()) {
                _ if compilation => 4,
                Some(ReleaseGroupPrimaryType::Album) => 0,
                Some(ReleaseGroupPrimaryType::Single) => 1,
                Some(ReleaseGroupPrimaryType::Ep) => 2,
                _ => 3,
            };
            HitRelease {
                id: r.id.clone(),
                group: group.map(|g| g.id.clone()),
                title: r.title.clone(),
                official: r.status == Some(ReleaseStatus::Official),
                kind,
                date: r.date.as_ref().map(|d| d.0.clone()).filter(|d| !d.is_empty()),
            }
        })
        .collect();
    Hit {
        recording: recording.id.clone(),
        title: recording.title.clone(),
        artists: recording.artist_credit.iter().flatten().map(|c| c.name.clone()).collect(),
        length: recording.length.map(|ms| f64::from(ms) / 1000.0),
        releases,
    }
}

/// A release as matching sees it (its tracks only if they were asked
/// for; a search hit's are left out, but counted as untitled ones).
fn converted(entity: &Entity) -> Release {
    let mut tracks = Vec::new();
    for (i, medium) in entity.media.iter().flatten().enumerate() {
        let disc = medium.position.unwrap_or(i as u32 + 1);
        match &medium.tracks {
            Some(list) => tracks.extend(list.iter().map(|t| Track {
                disc,
                position: t.position,
                title: t.title.clone(),
                length: t.length.map(|ms| f64::from(ms) / 1000.0),
                recording: t.recording.as_ref().map(|r| r.id.clone()),
                credits: t.artist_credit.as_deref().map(credits).unwrap_or_default(),
            })),
            None => tracks.extend((1..=medium.track_count).map(|position| Track { disc, position, ..Track::default() })),
        }
    }
    let group = entity.release_group.as_ref();
    let mut genres: Vec<&Genre> = entity.genres.iter().flatten().collect();
    if genres.is_empty() {
        genres = group.and_then(|g| g.genres.as_ref()).into_iter().flatten().collect();
    }
    genres.sort_by_key(|g| std::cmp::Reverse(g.count.unwrap_or(0)));
    let various = entity.artist_credit.iter().flatten().any(|c| c.artist.id == VARIOUS_ARTISTS);
    Release {
        id: entity.id.clone(),
        group: entity.release_group.as_ref().map(|g| g.id.clone()),
        title: entity.title.clone(),
        artist: entity.artist_credit.as_deref().map(credit).unwrap_or_default(),
        official: entity.status == Some(ReleaseStatus::Official),
        date: entity.date.as_ref().map(|d| d.0.clone()).filter(|d| !d.is_empty()),
        front: entity.cover_art_archive.as_ref().is_some_and(|c| c.front),
        discs: entity.media.as_ref().map_or(0, |m| m.len() as u32),
        tracks,
        credits: entity.artist_credit.as_deref().map(credits).unwrap_or_default(),
        first_released: group.and_then(|g| g.first_release_date.as_ref()).map(|d| d.0.clone()).filter(|d| !d.is_empty()),
        genres: genres.into_iter().map(|g| g.name.clone()).collect(),
        compilation: various || group.is_some_and(|g| g.secondary_types.contains(&ReleaseGroupSecondaryType::Compilation)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kept_releases_read_back_as_they_came() {
        let json = r#"{"id":"r1","title":"Modal Soul","status":"Official","date":"2005-11-11",
            "artist-credit":[{"name":"Nujabes","joinphrase":"","artist":{"id":"a1","name":"Nujabes","sort-name":"Nujabes"}}],
            "release-group":{"id":"g1","title":"Modal Soul"},
            "cover-art-archive":{"artwork":true,"back":false,"count":1,"darkened":false,"front":true},
            "media":[{"id":"m1","position":1,"track-count":1,"tracks":[{"id":"t1","title":"Feather","number":"1","length":175000,"position":1,
                "recording":{"id":"c1","title":"Feather"}}]}]}"#;
        let entity: Entity = serde_json::from_str(json).expect("a release");
        let dir = std::env::temp_dir().join(format!("synththing-mb-cache-{}", std::process::id()));
        let cache = Cache { dir: Some(dir.clone()) };
        cache.put("release", "r1", &entity);
        let kept: Entity = cache.get("release", "r1").expect("kept");
        std::fs::remove_dir_all(&dir).ok();
        let release = converted(&kept);
        assert_eq!((release.group.as_deref(), release.artist.as_str(), release.official, release.front), (Some("g1"), "Nujabes", true, true));
        assert_eq!(release.tracks[0].recording.as_deref(), Some("c1"));
        assert_eq!(release.tracks[0].length, Some(175.0));
    }

    #[test]
    fn recording_hits_read_as_they_come() {
        let json = r#"{"id":"c1","title":"Feather","length":175000,"video":false,
            "artist-credit":[{"name":"Nujabes","joinphrase":" feat. ","artist":{"id":"a1","name":"Nujabes","sort-name":"Nujabes"}},
                {"name":"Cise Starr","artist":{"id":"a2","name":"Cise Starr","sort-name":"Starr, Cise"}}],
            "releases":[{"id":"r1","title":"Modal Soul","status":"Official","date":"2005-11-11",
                "release-group":{"id":"g1","title":"Modal Soul","primary-type":"Album","secondary-types":[]},
                "media":[{"id":"m1","position":1,"track-count":14,"track":[{"id":"t1","number":"2","title":"Feather","length":175000}]}]},
                {"id":"r2","title":"Hydeout Productions","status":"Official",
                "release-group":{"id":"g2","title":"Hydeout Productions","primary-type":"Album","secondary-types":["Compilation"]}}]}"#;
        let recording: Recording = serde_json::from_str(json).expect("a recording");
        let hit = hit(&recording);
        assert_eq!((hit.artists.as_slice(), hit.length), (["Nujabes".to_string(), "Cise Starr".to_string()].as_slice(), Some(175.0)));
        assert_eq!(hit.releases.iter().map(|r| (r.id.as_str(), r.kind, r.official)).collect::<Vec<_>>(), [("r1", 0, true), ("r2", 4, true)]);
    }

    #[test]
    fn albums_found_are_one_wish_each() {
        let release = |id: &str, group: &str, status: &str| {
            format!(
                r#"{{"id":"{id}","title":"Discovery","status":"{status}","date":"2001-03-12",
                "artist-credit":[{{"name":"Daft Punk","artist":{{"id":"a1","name":"Daft Punk","sort-name":"Daft Punk"}}}}],
                "release-group":{{"id":"{group}","title":"Discovery","primary-type":"Album","secondary-types":[]}},
                "media":[{{"id":"m{id}","position":1,"track-count":14}}]}}"#
            )
        };
        let hits: Vec<Entity> = [release("r1", "g1", "Bootleg"), release("r2", "g1", "Official"), release("r3", "g2", "Official")]
            .iter()
            .map(|json| serde_json::from_str(json).expect("a release"))
            .collect();
        let wishes = album_wishes(&hits);
        assert_eq!(wishes.len(), 2, "one for each group");
        assert_eq!(wishes[0].release.as_deref(), Some("r2"), "its official release over a bootleg");
        assert_eq!((wishes[0].artist.as_deref(), wishes[0].year.as_deref(), wishes[0].release_type.as_deref(), wishes[0].tracks), (Some("Daft Punk"), Some("2001"), Some("Album"), 14));
    }

    #[test]
    fn an_artists_albums_are_counted_by_kind() {
        let json = r#"[
            {"id":"g1","title":"Modal Soul","primary-type":"Album","secondary-types":[],"first-release-date":"2005-11-11"},
            {"id":"g2","title":"Samurai Champloo","primary-type":"Album","secondary-types":["Soundtrack"],"first-release-date":"2004"},
            {"id":"g3","title":"Best Of","primary-type":"Album","secondary-types":["Compilation"],"first-release-date":"2010"},
            {"id":"g4","title":"Live in Tokyo","primary-type":"Album","secondary-types":["Live"]},
            {"id":"g5","title":"Remixes","primary-type":"EP","secondary-types":["Remix"],"first-release-date":"2003"},
            {"id":"g6","title":"Luv(sic)","primary-type":"Single","secondary-types":[],"first-release-date":"2001"}]"#;
        let groups: Vec<ReleaseGroup> = serde_json::from_str(json).expect("release groups");
        let albums = discography(&groups);
        let kinds: Vec<(&str, &str)> = albums.iter().map(|a| (a.id.as_str(), a.kind)).collect();
        assert_eq!(kinds, [("g6", "Single"), ("g5", "Other"), ("g2", "Album"), ("g1", "Album"), ("g3", "Compilation"), ("g4", "Live")], "oldest first, undated last");
        assert_eq!(albums[3].year.as_deref(), Some("2005"));
    }

    #[test]
    fn search_words_are_escaped() {
        let asked = Asked::parse("AC/DC  back: in OR black");
        assert_eq!(asked.anywhere, [r"AC\/DC", r"back\:", "in", "black"]);
        assert!(!asked.precise);
    }

    #[test]
    fn loose_searches_rank_hits_with_every_word_first() {
        assert_eq!(
            Asked::parse("Jane! long faces").query(&["recording"], &["artist"]),
            r"((recording:Jane\! OR artist:Jane\!) AND (recording:long OR artist:long) AND (recording:faces OR artist:faces))^4 OR recording:(Jane\! long faces) OR artist:(Jane\! long faces)"
        );
    }

    #[test]
    fn phrases_and_artists_are_asked_precisely() {
        let asked = Asked::parse(r#"jane! ARTIST:"the long faces" "big  sky" artist:solo"#);
        assert_eq!(asked.anywhere, [r"jane\!", r#""big  sky""#]);
        assert_eq!(asked.by, [r#""the long faces""#, "solo"]);
        assert_eq!(asked.query(&["release"], &["artist"]).matches(" AND ").count(), 3);
        assert!(asked.query(&["release"], &["artist"]).ends_with("(artist:solo)"));
        assert_eq!(Asked::parse(r#"x "unclosed"#).anywhere, ["x", r#""unclosed""#]);
        assert_eq!(Asked::parse("artist:Tool").query(&["artist", "alias"], &[]), "(artist:Tool OR alias:Tool)");
        assert!(Asked::parse(r#" "" artist: OR "#).is_empty());
    }

    #[test]
    fn queries_are_sent_whole() {
        let query = Asked::parse("Simon & Garfunkel 100% C++ #1").query(&["recording"], &["artist"]);
        let request = Recording::search(sent(&query)).limit(HITS).as_api_request(&MusicBrainzClient::default()).unwrap();
        let params = request.uri().query().unwrap().split('&').collect::<Vec<_>>();
        assert_eq!(params.len(), 3, "{params:?}");
        let sent = params.iter().find_map(|p| p.strip_prefix("query=")).unwrap();
        assert_eq!(percent_encoding::percent_decode_str(sent).decode_utf8().unwrap(), query);
    }

    #[test]
    fn phrases_escape_quotes() {
        assert_eq!(quoted(r#"The "Best" \ Of"#), r#""The \"Best\" \\ Of""#);
    }
}
