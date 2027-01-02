use super::super::models::{Animation, Diagram, Film, FilmProperty, ObjectId, SoundClip, Track};
use super::film_line::parts;
use super::film_text_read::FilmReader;
use super::film_words::FilmWord;
use super::motion_text::{MotionProblem, curve, join, number};
use super::motion_words::MotionWords;
use crate::core::l10n::YuragiTexts;
use crate::core::motion::YuragiCurve;
use crate::core::theme::{YuragiMotion, YuragiSwatch};

/// The whole timeline as a text that a person can write:
///
/// ```text
/// film 5
/// "Idea" from 0 to 5
///   at 0: pop 0.6
///   opacity: 0 = 0, 0.6 = 100
/// sound "Koto" at 0, volume 60
/// ```
///
/// It is read in every language of the app, and written in the one of the
/// person.
pub struct FilmText;

impl FilmText {
    /// `names` is how each object is called.
    #[must_use]
    pub fn write(diagram: &Diagram, names: &[(ObjectId, String)], texts: &YuragiTexts) -> String {
        let film = diagram.film();
        // In the others, a word could be two things.
        let texts = texts.in_code();
        let writer = Writer { diagram, names, texts };
        let mut lines = vec![writer.pair(FilmWord::Film, film.seconds)];
        if !film.stops.is_empty() {
            let stops: Vec<_> = film.stops.iter().map(|stop| number(*stop)).collect();
            lines.push(join(FilmWord::Stop.name(texts), &stops.join(&comma())));
        }
        for track in &film.tracks {
            lines.push(String::new());
            writer.track(track, film.seconds, &mut lines);
        }
        if !film.sounds.is_empty() {
            lines.push(String::new());
        }
        lines.extend(film.sounds.iter().map(|clip| writer.sound(clip)));
        lines.push(String::new());
        lines.join("\n")
    }

    /// The film that a text says, for this diagram.
    pub fn read(
        text: &str,
        diagram: &Diagram,
        names: &[(ObjectId, String)],
    ) -> Result<Film, Vec<MotionProblem>> {
        let film = Film::default();
        let mut reader = FilmReader { diagram, names, film, now: None };
        let mut problems = Vec::new();
        for (index, line) in text.lines().enumerate() {
            if let Err(kind) = parts(line).and_then(|parts| reader.add(parts)) {
                problems.push(MotionProblem { line: index + 1, kind });
            }
        }
        let mut film = reader.film;
        // What passes the end makes it longer, as when it is dragged.
        let ends = film.tracks.iter().map(|track| track.end).filter(|end| end.is_finite());
        let ends = ends.chain(film.sounds.iter().map(SoundClip::end));
        let clips = film.tracks.iter().flat_map(|track| &track.clips);
        let starts = film.tracks.iter().map(|track| track.start + Film::FRAME);
        let ends = ends.chain(starts).chain(clips.map(|clip| clip.start + clip.animation.seconds));
        film.seconds = ends.fold(film.seconds, f32::max).min(Film::LONGEST);
        for track in &mut film.tracks {
            track.end = track.end.min(film.seconds);
        }
        if problems.is_empty() { Ok(film) } else { Err(problems) }
    }

    /// The first line says that it is one of these texts.
    #[must_use]
    pub fn is_film(text: &str) -> bool {
        let first = text.lines().map(str::trim).find(|line| !line.is_empty());
        let word = first.and_then(|line| line.split_whitespace().next());
        word.and_then(FilmWord::find) == Some(FilmWord::Film)
    }
}

/// What goes between two things, only for who reads it.
fn comma() -> String {
    [',', ' '].into_iter().collect()
}

fn equals() -> String {
    [' ', '=', ' '].into_iter().collect()
}

struct Writer<'a> {
    diagram: &'a Diagram,
    names: &'a [(ObjectId, String)],
    texts: &'a YuragiTexts,
}

impl Writer<'_> {
    fn pair(&self, word: FilmWord, value: f32) -> String {
        join(word.name(self.texts), &number(value))
    }

    fn track(&self, track: &Track, seconds: f32, lines: &mut Vec<String>) {
        let name = self.names.iter().find(|(id, _)| *id == track.object);
        let Some((id, name)) = name else { return };
        let mut line = quoted(name);
        // Another one is called the same.
        if self.names.iter().any(|(other, one)| other != id && one == name) {
            line = join(&line, &id.0.to_string());
        }
        line = join(&line, &self.pair(FilmWord::From, track.start));
        if track.end < seconds {
            line = join(&line, &self.pair(FilmWord::To, track.end));
        }
        lines.push(line);
        for clip in &track.clips {
            let mut line = self.pair(FilmWord::At, clip.start);
            line.push(':');
            if clip.goes_out {
                line = join(&line, FilmWord::Leaves.name(self.texts));
            }
            let own = clip.animation.own().and_then(|id| self.diagram.animations().get(&id));
            let recipe = clip.animation.recipe;
            let recipe =
                own.map_or_else(|| recipe.name(self.texts).to_owned(), |own| quoted(&own.name));
            line = join(&join(&line, &recipe), &number(clip.animation.seconds));
            let usual = Animation::new(clip.animation.recipe, clip.animation.seconds).curve;
            lines.push(indented(&self.with_curve(line, clip.animation.curve, usual)));
        }
        for values in &track.lines {
            let word = FilmWord::Property(values.property).name(self.texts);
            let points = values.points.iter().map(|point| {
                let value = if values.property == FilmProperty::Color {
                    let swatch = YuragiSwatch::ALL.get(point.value.round() as usize);
                    swatch.copied().unwrap_or_default().name(self.texts).to_lowercase()
                } else {
                    number(point.value)
                };
                let point_text = [number(point.time), value].join(&equals());
                self.with_curve(point_text, point.curve, YuragiCurve::EASE_IN_OUT)
            });
            let points: Vec<_> = points.collect();
            let mut line = word.to_owned();
            line.push(':');
            lines.push(indented(&join(&line, &points.join(&comma()))));
        }
    }

    fn with_curve(&self, text: String, now: YuragiCurve, usual: YuragiCurve) -> String {
        if now == usual { text } else { join(&text, &curve(now, &MotionWords::of(self.texts))) }
    }

    fn sound(&self, clip: &SoundClip) -> String {
        let mut line = join(FilmWord::Sound.name(self.texts), &quoted(&clip.name));
        line = join(&line, &self.pair(FilmWord::At, clip.start));
        let long = clip.sound.seconds();
        let mut says = Vec::new();
        if clip.from > 0.0 {
            says.push(self.pair(FilmWord::Skips, clip.from));
        }
        if clip.from + clip.seconds < long - Film::FRAME {
            says.push(self.pair(FilmWord::Lasts, clip.seconds));
        }
        if (clip.volume - YuragiMotion::HUNDRED).abs() > 0.0 {
            says.push(self.pair(FilmWord::Volume, clip.volume));
        }
        for (word, value) in [(FilmWord::Comes, clip.comes), (FilmWord::Goes, clip.goes)] {
            if value > 0.0 {
                says.push(self.pair(word, value));
            }
        }
        if clip.is_muted {
            says.push(FilmWord::Muted.name(self.texts).to_owned());
        }
        std::iter::once(line).chain(says).collect::<Vec<_>>().join(&comma())
    }
}

fn quoted(name: &str) -> String {
    // A quote inside a name would end it.
    let name = name.replace(['\u{22}', '\n'], &' '.to_string());
    ['\u{22}'.to_string(), name, '\u{22}'.to_string()].concat()
}

fn indented(line: &str) -> String {
    [&' '.to_string(), &' '.to_string(), line].map(str::to_owned).concat()
}
