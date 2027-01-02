use super::super::models::{
    Animation, Clip, Diagram, Film, FilmLine, FilmPoint, FilmProperty, ObjectId, OwnAnimation,
    Recipe, SoundClip, Track,
};
use super::film_line::{Line, Part, number, unknown};
use super::film_words::FilmWord;
use super::motion_text::MotionProblemKind as Kind;
use crate::core::motion::YuragiCurve;
use crate::core::theme::YuragiMotion;

/// The film that a text says, line by line.
pub(super) struct FilmReader<'a> {
    pub diagram: &'a Diagram,
    /// How each object is called.
    pub names: &'a [(ObjectId, String)],
    pub film: Film,
    /// The object of the lines that come.
    pub now: Option<usize>,
}

impl FilmReader<'_> {
    pub fn add(&mut self, line: Vec<Part>) -> Result<(), Kind> {
        let mut line = Line { parts: line.into_iter().peekable() };
        if let Some(Part::Name(_)) = line.parts.peek() {
            return self.object(&mut line);
        }
        let Some((word, meaning)) = line.word()? else { return Ok(()) };
        match meaning {
            FilmWord::Film => {
                self.film.seconds = line.within(&word, [Film::FRAME, Film::LONGEST])?;
            }
            FilmWord::Stop => loop {
                let time = line.time(&word)?;
                if !self.film.stops_at(time) {
                    self.film.stops.push(time);
                    self.film.stops.sort_by(f32::total_cmp);
                }
                if line.parts.peek().is_none() {
                    break;
                }
            },
            FilmWord::Sound => self.sound(&mut line, &word)?,
            FilmWord::At => self.movement(&mut line, &word)?,
            FilmWord::Property(property) => self.values(&mut line, &word, property)?,
            _ => return Err(Kind::Unexpected(word)),
        }
        match line.parts.next() {
            Some(Part::Name(word) | Part::Word(word)) => Err(Kind::Unexpected(word)),
            None => Ok(()),
        }
    }

    /// `"Idea" from 0 to 5`. A number after the name tells it from others.
    fn object(&mut self, line: &mut Line) -> Result<(), Kind> {
        self.now = None;
        let Some(Part::Name(name)) = line.parts.next() else { return Ok(()) };
        let which = line.parts.next_if(|part| number(part).is_some());
        let which = which.as_ref().and_then(number);
        let is_it = |(id, one): &&(ObjectId, String)| {
            *one == name && which.is_none_or(|which| (which - id.0 as f32).abs() < 0.5)
        };
        let found = self.names.iter().find(is_it);
        let (object, _) = found.ok_or_else(|| Kind::NoObject(name.clone()))?;
        if self.film.track(*object).is_some() {
            return Err(Kind::Unexpected(name));
        }
        let mut track = Track {
            object: *object,
            start: 0.0,
            // Until the end, that a line of below can change.
            end: f32::INFINITY,
            clips: Vec::new(),
            lines: Vec::new(),
        };
        while let Some((word, meaning)) = line.word()? {
            match meaning {
                FilmWord::From => track.start = line.time(&word)?,
                FilmWord::To => track.end = line.time(&word)?,
                _ => return Err(Kind::Unexpected(word)),
            }
        }
        if track.start >= track.end {
            return Err(Kind::Order);
        }
        self.film.tracks.push(track);
        self.now = Some(self.film.tracks.len() - 1);
        Ok(())
    }

    fn track(&mut self) -> Result<&mut Track, Kind> {
        self.now.and_then(|now| self.film.tracks.get_mut(now)).ok_or(Kind::Loose)
    }

    /// `at 0: pop 0.6`, or `at 4: leaves fade 0.5, curve soft`.
    fn movement(&mut self, line: &mut Line, word: &str) -> Result<(), Kind> {
        let start = line.time(word)?;
        let leaves = |part: &Part| matches!(part, Part::Word(word) if FilmWord::find(word) == Some(FilmWord::Leaves));
        let goes_out = line.parts.next_if(leaves).is_some();
        let (name, recipe) = match line.parts.next() {
            Some(Part::Name(name)) => (name.clone(), self.own(&name)?),
            Some(Part::Word(word)) => match FilmWord::find(&word) {
                Some(FilmWord::Recipe(recipe)) => (word, recipe),
                _ => return Err(unknown(word)),
            },
            None => return Err(Kind::Unfinished),
        };
        let mut animation = Animation::new(recipe, YuragiMotion::FILM_CLIP);
        if line.parts.peek().is_some_and(|part| number(part).is_some()) {
            let limits = [Animation::SHORTEST, Animation::LONGEST];
            animation.seconds = line.within(&name, limits)?;
        }
        if line.has_curve() {
            animation.curve = line.curve(&name)?;
        }
        let track = self.track()?;
        if track.clips.len() >= Film::MOST_CLIPS {
            return Err(Kind::TooMany);
        }
        let id = u32::try_from(track.clips.len()).unwrap_or_default();
        track.clips.push(Clip { id, start, animation, goes_out });
        track.clips.sort_by(|a, b| a.start.total_cmp(&b.start));
        Ok(())
    }

    fn own(&self, name: &str) -> Result<Recipe, Kind> {
        let is_it = |own: &OwnAnimation| own.name == name;
        let found = self.diagram.animations().iter().find(|(_, own)| is_it(own));
        found.map(|(id, _)| Recipe::Own(*id)).ok_or_else(|| Kind::NoObject(name.to_owned()))
    }

    /// `opacity: 0 = 0, 0.6 = 100 curve soft`.
    fn values(&mut self, line: &mut Line, word: &str, property: FilmProperty) -> Result<(), Kind> {
        let mut points: Vec<FilmPoint> = Vec::new();
        while line.parts.peek().is_some() {
            let time = line.time(word)?;
            let value = match line.parts.peek() {
                Some(Part::Word(name)) if property == FilmProperty::Color => {
                    let color = FilmWord::color(name);
                    let color = color.ok_or_else(|| Kind::Unknown(name.clone(), None))?;
                    line.parts.next();
                    color
                }
                _ => line.within(word, property.limits())?,
            };
            let curve = if line.has_curve() { line.curve(word)? } else { YuragiCurve::EASE_IN_OUT };
            if points.last().is_some_and(|last| last.time >= time) {
                return Err(Kind::Order);
            }
            if points.len() >= FilmLine::MOST_POINTS {
                return Err(Kind::TooMany);
            }
            let id = u32::try_from(points.len()).unwrap_or_default();
            points.push(FilmPoint { id, time, value, curve });
        }
        if points.is_empty() {
            return Err(Kind::NoNumber(word.to_owned()));
        }
        let track = self.track()?;
        if track.line(property).is_some() {
            return Err(Kind::Unexpected(word.to_owned()));
        }
        track.lines.push(FilmLine { property, points });
        track.lines.sort_by_key(|line| line.property);
        Ok(())
    }

    /// `sound "Koto" at 0, lasts 5, volume 60`. The sound is one that the
    /// timeline has: a text cannot bring it.
    fn sound(&mut self, line: &mut Line, word: &str) -> Result<(), Kind> {
        let Some(Part::Name(name)) = line.parts.next() else {
            return Err(Kind::NoObject(word.to_owned()));
        };
        let has = self.diagram.film().sounds.iter().find(|clip| clip.name == name);
        let has = has.ok_or_else(|| Kind::NoObject(name.clone()))?;
        let (sound, pulses) = (has.sound.clone(), has.pulses.clone());
        let long = sound.seconds();
        let mut clip = SoundClip {
            id: u32::try_from(self.film.sounds.len()).unwrap_or_default(),
            name,
            sound,
            start: 0.0,
            from: 0.0,
            seconds: f32::INFINITY,
            volume: YuragiMotion::HUNDRED,
            comes: 0.0,
            goes: 0.0,
            is_muted: false,
            pulses,
        };
        while let Some((word, meaning)) = line.word()? {
            match meaning {
                FilmWord::At => clip.start = line.time(&word)?,
                FilmWord::Skips => clip.from = line.within(&word, [0.0, long])?,
                FilmWord::Lasts => {
                    clip.seconds = line.within(&word, [Film::FRAME, long + Film::FRAME])?;
                }
                FilmWord::Volume => {
                    clip.volume = line.within(&word, [0.0, SoundClip::LOUDEST])?;
                }
                FilmWord::Comes => clip.comes = line.within(&word, [0.0, long])?,
                FilmWord::Goes => clip.goes = line.within(&word, [0.0, long])?,
                FilmWord::Muted => clip.is_muted = true,
                _ => return Err(Kind::Unexpected(word)),
            }
        }
        // No longer than what it has left.
        let left = (long - clip.from).min(Film::LONGEST - clip.start);
        clip.seconds = clip.seconds.min(left).max(Film::FRAME);
        if self.film.sounds.len() >= Film::MOST_CLIPS {
            return Err(Kind::TooMany);
        }
        self.film.sounds.push(clip);
        Ok(())
    }
}
