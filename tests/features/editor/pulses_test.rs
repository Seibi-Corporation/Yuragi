//! The rhythm of a song, and the movements that go with it.

use yuragi::features::editor::{
    DiagramFile, EditorState, Film, FilmGrip, FilmPiece, PulseFinder, Wave,
};

use crate::helpers::sample_film::draw_film;
use crate::helpers::sample_sound::song;

#[test]
fn the_pulses_of_a_song_are_found() {
    for pace in [72.0, 100.0, 120.0, 140.0] {
        let song = song(12.0, pace);
        let pulses = PulseFinder::find(song.wave());
        let found = PulseFinder::pace(&pulses).unwrap();
        assert!((found - pace).abs() < 2.0, "{found} and not {pace}");
        let apart = 60.0 / pace;
        for pulse in pulses.iter() {
            let away = (pulse / apart - (pulse / apart).round()).abs() * apart;
            assert!(away < 0.04, "{pulse} is {away} away, at {pace}");
        }
        assert!(pulses.len() as f32 > 12.0 / apart - 3.0, "{}", pulses.len());
    }
}

#[test]
fn silence_has_no_rhythm() {
    for (samples, sides) in [(vec![0; 80_000], 2), (Vec::new(), 1), (vec![9; 100], 1)] {
        let pulses = PulseFinder::find(&Wave { rate: 8000, sides, samples });
        assert!(pulses.is_empty());
        assert_eq!(PulseFinder::pace(&pulses), None);
    }
}

fn starts(state: &EditorState) -> Vec<f32> {
    let film = state.diagram().film();
    let clips = film.tracks.iter().flat_map(|track| &track.clips);
    let mut starts: Vec<_> = clips.map(|clip| clip.start).collect();
    starts.sort_by(f32::total_cmp);
    starts
}

fn with_song() -> (EditorState, FilmPiece) {
    let mut state = EditorState::default();
    draw_film(&mut state);
    state.add_sound("Song".to_owned(), song(6.0, 100.0), 0.0);
    state.turn_rhythm();
    let piece = state.reel.selected.unwrap();
    (state, piece)
}

#[test]
fn the_movements_go_to_the_rhythm() {
    let (mut state, piece) = with_song();
    let taps: Vec<_> = state.selected_sound().unwrap().taps().collect();
    let is_on = |start: f32| taps.iter().any(|tap| (tap - start).abs() <= Film::FRAME);
    let was = starts(&state);
    state.follow_rhythm(false);
    for (was, now) in was.iter().zip(starts(&state)) {
        assert!(is_on(now), "{now} in {taps:?}");
        assert!((was - now).abs() <= 0.35, "{was} went to {now}");
    }
    state.undo();
    assert_eq!(starts(&state), was);
    state.select_piece(Some(piece));
    state.follow_rhythm(true);
    let now = starts(&state);
    for pair in now.windows(2) {
        assert!((pair[1] - pair[0] - 0.6).abs() < 0.06, "{now:?}");
    }
}

#[test]
fn what_is_dragged_stops_on_a_pulse() {
    let (state, _) = with_song();
    let film = state.diagram().film();
    let track = &film.tracks[0];
    let clip = &track.clips[0];
    let tap = film.sounds[0].taps().find(|tap| *tap > clip.start + 0.3).unwrap();
    let by = tap - clip.start + 0.03;
    let piece = FilmPiece::Clip(track.object, clip.id);
    let now = -9.0;
    let found = film.beside(piece, FilmGrip::Start, by, 0.05, now);
    assert!((found - (tap - clip.start)).abs() < 0.021, "{found} {by}");
}

#[test]
fn the_rhythm_is_found_again_in_the_file() {
    let (state, _) = with_song();
    let text = serde_json::to_string(&DiagramFile::from_diagram(state.diagram())).unwrap();
    let read = serde_json::from_str::<DiagramFile>(&text).unwrap().into_draft().unwrap();
    assert_eq!(&read.diagram, state.diagram());
}
