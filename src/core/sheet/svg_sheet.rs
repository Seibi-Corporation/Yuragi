use std::collections::BTreeSet;
use std::fmt::Write as _;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use egui::{Color32, Rect};
use image::ExtendedColorType::Rgba8;
use image::ImageEncoder as _;
use image::codecs::png::PngEncoder;
use kurbo::{BezPath, PathEl, Point};

use super::mark::{Ink, LinkGoal, Mark, Patch, Sheet, Way, Words};
use super::svg_code::{attribute, color, escaped, number};
use crate::core::errors::Failure;
use crate::core::theme::{YuragiTypography, YuragiWeight};

/// A sheet as an SVG: any browser opens it, and its words can be copied.
pub struct SvgSheet;

/// What is written down, and how many gradients and cuts it has.
#[derive(Default)]
struct Page {
    code: String,
    names: usize,
    /// What the names of this part have before.
    part: String,
    clip: Option<Rect>,
}

impl SvgSheet {
    pub fn write(sheet: &Sheet) -> Result<String, Failure> {
        let mut page = Page::new("");
        let [wide, tall] = [number(sheet.size.x), number(sheet.size.y)];
        let _ = writeln!(
            page.code,
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{wide}" height="{tall}" viewBox="0 0 {wide} {tall}" role="img">"#,
        );
        let _ = writeln!(page.code, "  <title>{}</title>", escaped(&sheet.name));
        let used = sheet.marks.iter().filter_map(|(_, mark)| match mark {
            Mark::Words(words) => Some(words.weight),
            _ => None,
        });
        let used: BTreeSet<_> = used.collect();
        if !used.is_empty() {
            let _ = writeln!(page.code, "  <style>\n{}  </style>", Self::fonts(used));
        }
        page.marks(sheet)?;
        for one in &sheet.links {
            let LinkGoal::Web(address) = &one.goal else { continue };
            let (corner, size) = (one.place.min, one.place.size());
            let [x, y, wide, tall] = [corner.x, corner.y, size.x, size.y].map(number);
            let _ = writeln!(
                page.code,
                r#"  <a href="{}" target="_blank" rel="noopener"><title>{}</title><rect x="{x}" y="{y}" width="{wide}" height="{tall}" fill-opacity="0"/></a>"#,
                escaped(address),
                escaped(&one.name),
            );
        }
        page.code.push_str("</svg>\n");
        Ok(page.code)
    }

    /// Only what is painted, to go inside of another one. `name` is not the one
    /// of any other part of it.
    pub fn part(sheet: &Sheet, name: &str) -> Result<String, Failure> {
        let mut page = Page::new(name);
        page.marks(sheet)?;
        Ok(page.code)
    }

    /// The letters go inside, so they are the same in every computer.
    pub fn fonts(weights: impl IntoIterator<Item = YuragiWeight>) -> String {
        let mut code = String::new();
        for weight in weights {
            let (family, number) = (YuragiTypography::FAMILY, weight.number());
            let file = STANDARD.encode(weight.file());
            let _ = writeln!(
                code,
                "    @font-face {{ font-family: {family}; font-weight: {number}; src: url(data:font/ttf;base64,{file}); }}",
            );
        }
        code
    }
}

impl Page {
    fn new(part: &str) -> Self {
        Self { part: part.to_owned(), ..Self::default() }
    }

    fn marks(&mut self, sheet: &Sheet) -> Result<(), Failure> {
        for (clip, mark) in &sheet.marks {
            self.cut(*clip);
            match mark {
                Mark::Way(way) => self.way(way),
                Mark::Words(words) => self.words(words),
                Mark::Patch(patch) => self.patch(patch)?,
            }
        }
        self.cut(None);
        Ok(())
    }

    fn name(&mut self, kind: &str) -> String {
        self.names += 1;
        format!("{kind}{}{}", self.part, self.names)
    }

    /// From now on, only what is in this part is seen.
    fn cut(&mut self, clip: Option<Rect>) {
        if self.clip == clip {
            return;
        }
        if self.clip.take().is_some() {
            self.code.push_str("  </g>\n");
        }
        if let Some(rect) = clip {
            let name = self.name("cut");
            let _ = write!(self.code, r#"  <clipPath id="{name}"><rect"#);
            frame(&mut self.code, rect);
            let _ = write!(self.code, "/></clipPath>\n  <g clip-path=\"url(#{name})\">\n");
        }
        self.clip = clip;
    }

    fn way(&mut self, way: &Way) {
        let fill = way.fill.map(|ink| match ink {
            Ink::Flat(flat) => Ok(flat),
            Ink::Fade { ends: [from, to], colors } => {
                let sides = [("x1", from.x), ("y1", from.y), ("x2", to.x), ("y2", to.y)];
                Err(self.gradient(
                    "linearGradient",
                    sides.map(|(side, at)| (side, number(at))),
                    colors,
                ))
            }
            Ink::Round { middle, reach, colors } => {
                let [x, y] = [number(middle.x), number(middle.y)];
                let scale =
                    format!("translate({x} {y}) scale({} {})", number(reach.x), number(reach.y));
                let zero = || "0".to_owned();
                let sides = [("cx", zero()), ("cy", zero()), ("r", "1".to_owned())];
                let [cx, cy, r] = sides;
                Err(self.gradient(
                    "radialGradient",
                    [cx, cy, r, ("gradientTransform", scale)],
                    colors,
                ))
            }
        });
        self.code.push_str("  <path");
        attribute(&mut self.code, "d", &steps(&way.path));
        match fill {
            Some(Ok(flat)) => self.color("fill", "fill-opacity", flat),
            Some(Err(name)) => attribute(&mut self.code, "fill", &format!("url(#{name})")),
            None => attribute(&mut self.code, "fill", "none"),
        }
        if fill_has_holes(&way.path) {
            attribute(&mut self.code, "fill-rule", "evenodd");
        }
        if let Some(line) = way.line {
            self.color("stroke", "stroke-opacity", line.color);
            attribute(&mut self.code, "stroke-width", &number(line.width));
            if way.is_round {
                attribute(&mut self.code, "stroke-linejoin", "round");
            }
        }
        self.code.push_str("/>\n");
    }

    /// Writes it before who uses it, and gives its name.
    fn gradient(&mut self, kind: &str, sides: [(&str, String); 4], colors: [Color32; 2]) -> String {
        let name = self.name("fade");
        let _ = write!(self.code, r#"  <{kind} id="{name}" gradientUnits="userSpaceOnUse""#);
        for (side, value) in sides {
            attribute(&mut self.code, side, &value);
        }
        self.code.push('>');
        for (place, one) in ["0", "1"].into_iter().zip(colors) {
            self.code.push_str("<stop");
            attribute(&mut self.code, "offset", place);
            self.color("stop-color", "stop-opacity", one);
            self.code.push_str("/>");
        }
        let _ = writeln!(self.code, "</{kind}>");
        name
    }

    fn color(&mut self, name: &str, opacity: &str, one: Color32) {
        color(&mut self.code, name, opacity, one.to_srgba_unmultiplied());
    }

    fn words(&mut self, words: &Words) {
        self.code.push_str("  <text");
        let (angle, around) = words.turn;
        let each = [
            ("x", number(words.start.x)),
            ("y", number(words.start.y)),
            ("font-family", format!("{}, sans-serif", YuragiTypography::FAMILY)),
            ("font-size", number(words.size)),
            ("font-weight", words.weight.number().to_string()),
            // Another font would take the same room.
            ("textLength", number(words.width)),
            ("lengthAdjust", "spacingAndGlyphs".to_owned()),
        ];
        for (name, value) in each {
            attribute(&mut self.code, name, &value);
        }
        if angle != 0.0 {
            let (x, y) = (number(around.x), number(around.y));
            let turn = format!("rotate({} {x} {y})", number(angle.to_degrees()));
            attribute(&mut self.code, "transform", &turn);
        }
        self.color("fill", "fill-opacity", words.color);
        let _ = writeln!(self.code, ">{}</text>", escaped(&words.text()));
    }

    fn patch(&mut self, patch: &Patch) -> Result<(), Failure> {
        let file = STANDARD.encode(png(patch)?);
        self.code.push_str("  <image");
        frame(&mut self.code, patch.place);
        attribute(&mut self.code, "href", &format!("data:image/png;base64,{file}"));
        self.code.push_str("/>\n");
        Ok(())
    }
}

fn frame(code: &mut String, rect: Rect) {
    let sides =
        [("x", rect.min.x), ("y", rect.min.y), ("width", rect.width()), ("height", rect.height())];
    for (name, value) in sides {
        attribute(code, name, &number(value));
    }
}

fn png(patch: &Patch) -> Result<Vec<u8>, Failure> {
    let mut file = Vec::new();
    let pixels: Vec<u8> = patch.pixels.iter().flat_map(Color32::to_srgba_unmultiplied).collect();
    let [wide, tall] = patch.size.map(|side| u32::try_from(side).unwrap_or(u32::MAX));
    let made = PngEncoder::new(&mut file).write_image(&pixels, wide, tall, Rgba8);
    made.map_err(|_| Failure::ExportFailed)?;
    Ok(file)
}

fn fill_has_holes(path: &BezPath) -> bool {
    let starts = path.elements().iter().filter(|one| matches!(one, PathEl::MoveTo(_)));
    starts.count() > 1
}

fn steps(path: &BezPath) -> String {
    let place = |at: Point| [number(at.x as f32), number(at.y as f32)].join(" ");
    let each = path.elements().iter().map(|step| match *step {
        PathEl::MoveTo(to) => format!("M{}", place(to)),
        PathEl::LineTo(to) => format!("L{}", place(to)),
        PathEl::QuadTo(by, to) => format!("Q{} {}", place(by), place(to)),
        PathEl::CurveTo(from, by, to) => format!("C{} {} {}", place(from), place(by), place(to)),
        PathEl::ClosePath => "Z".to_owned(),
    });
    each.collect::<Vec<_>>().join(" ")
}
