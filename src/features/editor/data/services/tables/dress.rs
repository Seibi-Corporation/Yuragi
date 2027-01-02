//! The figures take what their row says.

use std::collections::HashMap;

use super::super::super::models::{Diagram, ObjectId, Shape, Source};
use super::Table;
use crate::core::l10n::AppLanguage;
use crate::core::theme::YuragiSwatch;

/// How many rows have a figure, of how many.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Dressed {
    pub found: usize,
    pub rows: usize,
}

impl Table {
    /// The columns that a person would choose first, by their names.
    #[must_use]
    pub fn guess(&self, path: &str) -> Source {
        let find = |names: &[&str]| {
            let is_one = |one: &&String| names.contains(&one.to_lowercase().as_str());
            self.columns.iter().find(is_one).cloned()
        };
        Source {
            path: path.to_owned(),
            sheet: self.sheet.clone(),
            name: find(&NAMES).or_else(|| self.columns.first().cloned()).unwrap_or_default(),
            level: find(&LEVELS),
            words: find(&WORDS),
            color: find(&COLORS),
        }
    }

    /// Changes only what is different, so it can be done at any moment.
    pub fn dress(&self, diagram: &mut Diagram, source: &Source) -> Dressed {
        let Some(name) = self.column(&source.name) else { return Dressed::default() };
        let figures = figures(diagram);
        let column = |one: &Option<String>| one.as_ref().and_then(|one| self.column(one));
        let (level, words, color) =
            (column(&source.level), column(&source.words), column(&source.color));
        let numbers = |column: usize| {
            let all = self.rows.iter().filter_map(|row| number(self.cell(row, column)));
            all.fold(None, |ends: Option<[f32; 2]>, one| {
                let [least, most] = ends.unwrap_or([one, one]);
                Some([least.min(one), most.max(one)])
            })
        };
        let most = level.and_then(numbers).map_or(1.0, |[_, most]| most);
        let ends = color.and_then(numbers).unwrap_or([0.0, 1.0]);
        let mut dressed = Dressed::default();
        for row in &self.rows {
            let key = key(self.cell(row, name));
            if key.is_empty() {
                continue;
            }
            dressed.rows += 1;
            let Some(ids) = figures.get(&key) else { continue };
            dressed.found += 1;
            for id in ids {
                let Some(shape) = diagram.shape(*id) else { continue };
                let mut new = shape.clone();
                if new.name.is_empty() {
                    // Its words can change, and it is still the same one.
                    self.cell(row, name).clone_into(&mut new.name);
                }
                if let Some(level) = level.and_then(|column| number(self.cell(row, column)))
                    && new.kind.has_level()
                {
                    new.level = filled(level, most);
                }
                if let Some(words) = words {
                    self.cell(row, words).clone_into(&mut new.text);
                }
                let swatch = color.and_then(|column| painted(self.cell(row, column), ends));
                new.swatch = swatch.unwrap_or(new.swatch);
                if new != *shape
                    && let Some(shape) = diagram.shape_mut(*id)
                {
                    *shape = new;
                }
            }
        }
        dressed
    }
}

/// The figures that each name has: the one that the person gave, or its words.
fn figures(diagram: &Diagram) -> HashMap<String, Vec<ObjectId>> {
    let mut figures: HashMap<String, Vec<ObjectId>> = HashMap::new();
    for shape in diagram.shapes() {
        let tech = shape.tech.as_ref().map(|tech| tech.name.as_str());
        let name = [shape.name.as_str(), shape.called(), tech.unwrap_or_default()];
        if let Some(name) = name.into_iter().find(|name| !name.trim().is_empty()) {
            figures.entry(key(name)).or_default().push(shape.id);
        }
    }
    figures
}

/// Large and small letters are the same, and the spaces around do not count.
fn key(name: &str) -> String {
    let words: Vec<_> = name.split_whitespace().map(str::to_lowercase).collect();
    words.join("_")
}

/// As people write them: with a sign of money or of percent, and with commas or
/// points between the thousands.
fn number(text: &str) -> Option<f32> {
    let is_part = |one: &char| one.is_ascii_digit() || matches!(one, '.' | ',' | '-');
    if !text.chars().any(|one| one.is_ascii_digit()) || text.chars().any(char::is_alphabetic) {
        return None;
    }
    let digits: String = text.chars().filter(is_part).collect();
    let (point, comma) = (digits.rfind('.'), digits.rfind(','));
    let marks = |mark: char| digits.matches(mark).count();
    // The last mark is the one of the decimals, unless it is of the thousands.
    let decimals = match (point, comma) {
        (Some(point), Some(comma)) => Some(point.max(comma)),
        (Some(point), None) => (marks('.') == 1).then_some(point),
        (None, Some(comma)) => {
            Some(comma).filter(|comma| marks(',') == 1 && digits.len() - comma - 1 != THOUSAND)
        }
        (None, None) => None,
    };
    let clean = digits.char_indices().filter_map(|(at, one)| match one {
        '.' | ',' => (Some(at) == decimals).then_some('.'),
        one => Some(one),
    });
    clean.collect::<String>().parse::<f32>().ok().filter(|one| one.is_finite())
}

/// From parts of one, from a hundred, or from the largest of the column.
fn filled(level: f32, most: f32) -> f32 {
    let scale = if most <= 1.0 {
        Shape::FULL
    } else if most <= Shape::FULL {
        1.0
    } else {
        Shape::FULL / most
    };
    (level * scale).clamp(0.0, Shape::FULL)
}

/// The name of a color in any language, or a number: the low ones are of alarm,
/// and the high ones are fine.
fn painted(text: &str, [least, most]: [f32; 2]) -> Option<YuragiSwatch> {
    let wanted = text.trim().to_lowercase();
    if wanted.is_empty() {
        return None;
    }
    let is_it = |swatch: &YuragiSwatch| {
        AppLanguage::ALL
            .iter()
            .any(|language| swatch.name(language.texts()).to_lowercase() == wanted)
    };
    if let Some(swatch) = YuragiSwatch::ALL.into_iter().find(is_it) {
        return Some(swatch);
    }
    if let Some((_, swatch)) = USUAL.into_iter().find(|(names, _)| names.contains(&wanted.as_str()))
    {
        return Some(swatch);
    }
    let above = number(&wanted)? - least;
    let third = (most - least) / f32::from(THIRDS);
    Some(match above {
        above if above < third => YuragiSwatch::Crimson,
        above if above < 2.0 * third => YuragiSwatch::Amber,
        _ => YuragiSwatch::Green,
    })
}

const THIRDS: u8 = 3;
const THOUSAND: usize = 3;
const NAMES: [&str; 8] = ["nombre", "name", "figura", "paso", "nom", "nome", "máquina", "maquina"];
const LEVELS: [&str; 9] =
    ["nivel", "level", "valor", "value", "avance", "progress", "porcentaje", "percent", "%"];
const WORDS: [&str; 5] = ["texto", "text", "words", "palabras", "etiqueta"];
const COLORS: [&str; 6] = ["color", "estado", "status", "state", "couleur", "farbe"];
/// How people call the colors that have another name here.
const USUAL: [(&[&str], YuragiSwatch); 7] = [
    (&["rojo", "red", "vermelho", "rouge", "rosso", "rot"], YuragiSwatch::Crimson),
    (&["naranja", "orange", "laranja", "arancione"], YuragiSwatch::Vermilion),
    (&["amarillo", "yellow", "amarelo", "jaune", "giallo", "gelb"], YuragiSwatch::Amber),
    (&["verde", "green", "vert", "grün"], YuragiSwatch::Green),
    (&["azul", "blue", "bleu", "blu", "blau"], YuragiSwatch::Blue),
    (&["negro", "black", "preto", "noir", "nero", "schwarz"], YuragiSwatch::Ink),
    (&["blanco", "white", "branco", "blanc", "bianco", "weiß"], YuragiSwatch::Paper),
];
