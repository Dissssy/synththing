//! Matching a song to MusicBrainz by hand, in Song info > File: search for
//! it (by its title and artist, or whatever's typed), and pick which of
//! the recordings found it is, on which album. The song alone is matched
//! to that release's track, as picked (`App::match_tracks`).

use std::sync::mpsc;

use eframe::egui;

use super::App;
use crate::fields::{Facts, Field};
use crate::lookup::matching::{Candidate, Release, Song};
use crate::lookup::musicbrainz::MusicBrainz;
use crate::song_info::format_length;

/// A song (by key) being matched by hand: what it's searched by, and
/// where that's got to.
pub(super) struct Manual {
    key: String,
    song: Song,
    query: String,
    step: Step,
}

enum Step {
    Searching(mpsc::Receiver<Result<Vec<Candidate>, String>>),
    Found(Result<Vec<Candidate>, String>),
    /// Its release is being fetched, to match the song to the recording's
    /// track on it.
    Matching(String, mpsc::Receiver<Result<Release, String>>),
}

/// Ask MusicBrainz (off the UI thread) with `ask`; the answer comes
/// through the receiver, with a repaint.
fn ask<T: Send + 'static>(ctx: &egui::Context, ask: impl FnOnce(&mut MusicBrainz) -> anyhow::Result<T> + Send + 'static) -> mpsc::Receiver<Result<T, String>> {
    let (send, receive) = mpsc::channel();
    let ctx = ctx.clone();
    let started = std::thread::Builder::new().name("manual match".into()).spawn({
        let send = send.clone();
        move || {
            let _ = send.send(ask(&mut MusicBrainz::new()).map_err(|e| format!("{e:#}")));
            ctx.request_repaint();
        }
    });
    if let Err(e) = started {
        let _ = send.send(Err(e.to_string()));
    }
    receive
}

impl Manual {
    /// Search for `song` (by key) by its title and artist.
    fn start(ctx: &egui::Context, key: String, song: &crate::song_store::Song) -> Self {
        let facts = Facts::of(song);
        let title = facts.text(Field::Title).map_or_else(|| song.name.clone(), |t| t.into_owned());
        let artist = facts.text(Field::Artist).map(|a| a.into_owned());
        let query = [Some(title.clone()), artist.clone()].into_iter().flatten().collect::<Vec<_>>().join(" ");
        let song = Song { key: key.clone(), title, artist, length: facts.number(Field::Length), ..Song::default() };
        let step = Step::Searching(Self::search(ctx, &song, &query));
        Manual { key, song, query, step }
    }

    fn search(ctx: &egui::Context, song: &Song, query: &str) -> mpsc::Receiver<Result<Vec<Candidate>, String>> {
        let (song, query) = (song.clone(), query.to_string());
        ask(ctx, move |musicbrainz| musicbrainz.candidates(&song, &query))
    }
}

impl App {
    /// Song info > File: a way to find the song `key` on MusicBrainz and
    /// pick what it is, when online lookups are on.
    pub(super) fn manual_match_ui(&mut self, ui: &mut egui::Ui, key: &str) {
        let open = self.lookup.manual.as_ref().is_some_and(|m| m.key == key);
        ui.add_space(4.0);
        if !open {
            let find = ui.button("Find it on MusicBrainz...").on_hover_text("Search MusicBrainz for this song, and pick which of the closest it is");
            if find.clicked()
                && let Some(song) = self.songs.get_by_key(key)
            {
                self.lookup.manual = Some(Manual::start(ui.ctx(), key.to_string(), song));
            }
            return;
        }
        let Some(manual) = self.lookup.manual.as_mut() else { return };
        // (Answers in.)
        match &manual.step {
            Step::Searching(receive) => {
                if let Ok(found) = receive.try_recv() {
                    manual.step = Step::Found(found);
                }
            }
            Step::Matching(recording, receive) => {
                if let Ok(release) = receive.try_recv() {
                    let recording = recording.clone();
                    match release {
                        Ok(release) => {
                            let track = release.tracks.iter().position(|t| t.recording.as_deref() == Some(recording.as_str()));
                            match track {
                                Some(track) => {
                                    let id = release.id.clone();
                                    self.lookup.kept.keep_release(release);
                                    self.lookup.manual = None;
                                    self.match_tracks(&id, &[key.to_string()], &[track]);
                                    return;
                                }
                                None => manual.step = Step::Found(Err("That recording isn't on that release's track list".into())),
                            }
                        }
                        Err(e) => manual.step = Step::Found(Err(e)),
                    }
                }
            }
            Step::Found(_) => {}
        }
        let mut close = false;
        let mut search = false;
        let mut picked: Option<Candidate> = None;
        ui.horizontal(|ui| {
            let edit = ui.add(egui::TextEdit::singleline(&mut manual.query).hint_text("Title and artist").desired_width(260.0));
            search = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            search |= ui.button("Search").clicked();
            close = ui.button("Close").clicked();
        });
        ui.weak("The closest recordings MusicBrainz has, the likeliest first. Pick the one it is to match this song to it.");
        match &manual.step {
            Step::Searching(_) => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.weak("Searching MusicBrainz...");
                });
            }
            Step::Matching(..) => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.weak("Matching...");
                });
            }
            Step::Found(Err(e)) => {
                ui.colored_label(ui.visuals().warn_fg_color, format!("Couldn't search MusicBrainz: {e}"));
            }
            Step::Found(Ok(found)) if found.is_empty() => {
                ui.weak("Nothing found. Try fewer words, or the title as it's written on the album.");
            }
            Step::Found(Ok(found)) => {
                egui::Grid::new("manual_match").num_columns(2).striped(true).show(ui, |ui| {
                    for candidate in found {
                        if ui.button("This one").on_hover_text("Match this song to this recording, on this album").clicked() {
                            picked = Some(candidate.clone());
                        }
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.strong(&candidate.title);
                                ui.hyperlink_to("Open", format!("https://musicbrainz.org/recording/{}", candidate.recording))
                                    .on_hover_text("This recording on MusicBrainz");
                            });
                            let mut detail = vec![candidate.artist.clone()];
                            let year = candidate.date.as_deref().and_then(|d| d.get(..4)).map(|y| format!(" ({y})")).unwrap_or_default();
                            detail.push(format!("{}{year}", candidate.album));
                            if let Some(length) = candidate.length {
                                detail.push(format_length(length));
                            }
                            ui.weak(detail.join(" \u{b7} "));
                        });
                        ui.end_row();
                    }
                });
            }
        }
        if close {
            self.lookup.manual = None;
        } else if let Some(candidate) = picked {
            let release = candidate.release.clone();
            manual.step = Step::Matching(candidate.recording, ask(ui.ctx(), move |musicbrainz| musicbrainz.kept_or_fetched_release(&release)));
        } else if search && !manual.query.trim().is_empty() {
            manual.step = Step::Searching(Manual::search(ui.ctx(), &manual.song, &manual.query));
        }
    }
}
