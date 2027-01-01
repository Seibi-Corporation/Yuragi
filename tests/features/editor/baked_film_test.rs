//! The tracks of a film in a flat array, and back.

use egui::pos2;
use yuragi::features::editor::{Animation, BakedFilm, Diagram, FilmProperty, Recipe, ShapeKind};

fn film() -> Diagram {
    let mut state = yuragi::features::editor::EditorState::default();
    let ids = [0.0, 300.0].map(|x| state.add_shape(ShapeKind::Rounded, pos2(x, 0.0)));
    let mut diagram = state.diagram().clone();
    let mut film = diagram.film().clone();
    film.add_clip(ids[0], Animation::new(Recipe::Pop, 1.2), 0.5);
    film.add_track(ids[1], 0.0);
    let track = film.track_mut(ids[1]).unwrap();
    for (time, value) in [(0.0, 0.0), (2.0, 240.0), (4.0, -60.0)] {
        track.set_value(FilmProperty::X, time, value);
    }
    track.set_value(FilmProperty::Turn, 1.0, 90.0);
    assert!(diagram.set_film(film));
    diagram
}

#[test]
fn each_picture_is_the_one_of_the_timeline() {
    let diagram = film();
    let baked = BakedFilm::of(&diagram).unwrap();
    let film = diagram.film();
    assert_eq!(baked.objects().len(), 2);
    let pictures = (film.seconds * 30.0) as usize;
    for object in baked.objects() {
        let size = diagram.shape(*object).unwrap().frame.size();
        let poses = baked.poses(*object, 0..pictures).unwrap();
        assert_eq!(poses.len(), pictures);
        for (picture, pose) in poses.iter().enumerate() {
            let time = picture as f32 / 30.0;
            let seen = film.pose(*object, time, size, diagram.animations()).unwrap();
            assert_eq!(pose.numbers().map(f32::to_bits), seen.numbers().map(f32::to_bits));
        }
        assert_eq!(baked.poses(*object, 40..45).unwrap(), poses[40..45]);
    }
    let whole = BakedFilm::values(&diagram, baked.objects()).len() * 4;
    println!("{} of {whole}", baked.bytes().len());
    assert!(baked.bytes().len() * 3 < whole, "{} of {whole}", baked.bytes().len());
}

#[test]
fn without_tracks_there_is_nothing_to_bake() {
    assert!(BakedFilm::of(&Diagram::default()).is_none());
}
