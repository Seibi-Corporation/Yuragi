use egui::{Align2, Color32, Painter, Rect, Stroke, StrokeKind, vec2};

use super::super::super::super::data::models::{
    Chip, ChipKind, DevicePlaces, PinId, Reading, Shape,
};
use super::super::super::super::data::services::{Assembler, Devices, DigitShape, Player};
use super::super::names::chip_names::letters;
use super::chip_painter::ChipPainter;
use crate::core::theme::{
    YuragiCanvas, YuragiColors, YuragiMotion, YuragiRadius, YuragiSpacing, YuragiTypography,
};

/// The screens, the keys and the processor. Without a player everything is off.
pub struct DevicePainter<'a> {
    painter: &'a Painter,
    player: Option<&'a Player>,
    shape: &'a Shape,
    chip: Chip,
    screen: Rect,
    zoom: f32,
    colors: YuragiColors,
}

impl<'a> DevicePainter<'a> {
    pub fn paint(
        painter: &'a Painter,
        player: Option<&'a Player>,
        shape: &'a Shape,
        frame: Rect,
        zoom: f32,
    ) {
        let Some(chip) = shape.chip else { return };
        let body = ChipPainter::body(shape, frame, zoom);
        let colors = YuragiColors::of(painter.ctx());
        let screen = DevicePlaces::screen(&chip, body);
        let device = Self { painter, player, shape, chip, screen, zoom, colors };
        match chip.kind {
            ChipKind::Digits => device.digits(),
            ChipKind::Segments => {
                let value = device.value(PinId::FIRST).unwrap_or_default();
                device.panel();
                device.digit(screen, value, true);
            }
            ChipKind::LedBar | ChipKind::Matrix => device.lights(),
            ChipKind::Rgb => device.rgb(),
            ChipKind::Buzzer => device.buzzer(),
            ChipKind::TextScreen => device.letters(),
            ChipKind::Dip | ChipKind::Keypad => device.keys(),
            ChipKind::Keyboard => device.keyboard(),
            ChipKind::Cpu => device.processor(body),
            _ => {}
        }
    }

    fn value(&self, pin: u32) -> Option<u64> {
        match self.player?.reading(self.shape.id, Some(pin))?.0 {
            Reading::Value(value) => Some(value),
            Reading::Loose | Reading::Fight => None,
        }
    }

    fn place(&self, index: usize) -> Rect {
        DevicePlaces::place(&self.chip, self.screen, index)
    }

    /// The glass of a screen.
    fn panel(&self) {
        let edge = self.screen.expand(YuragiSpacing::GAP_4 * self.zoom);
        let radius = YuragiRadius::CONTROL / 2.0 * self.zoom;
        let line = Stroke::new(1.0, self.colors.border);
        self.painter.rect(edge, radius, self.colors.surface, line, StrokeKind::Inside);
    }

    const fn light(&self, is_on: bool) -> Color32 {
        if is_on { self.colors.selection } else { self.colors.divider }
    }

    fn digits(&self) {
        self.panel();
        let count = usize::from(self.chip.bits.div_ceil(4));
        let value = self.value(PinId::FIRST);
        for index in 0..count {
            let first = (count - 1 - index) * 4;
            let strokes = value.map_or(0, |value| DigitShape::strokes_of((value >> first) & 15));
            self.digit(self.place(index), strokes, false);
        }
    }

    fn digit(&self, place: Rect, strokes: u64, has_dot: bool) {
        let place = place.shrink2(vec2(place.width() * YuragiCanvas::DIGIT_GAP, 0.0));
        let (lines, thick) = DigitShape::strokes(place);
        for (index, line) in lines.into_iter().enumerate() {
            let color = self.light(strokes >> index & 1 == 1);
            self.painter.line_segment(line, Stroke::new(thick, color));
        }
        if has_dot {
            let (dot, radius) = DigitShape::dot(place);
            self.painter.circle_filled(dot, radius, self.light(strokes >> lines.len() & 1 == 1));
        }
    }

    /// A row of lights, or several. The first bit is the one on the right.
    fn lights(&self) {
        self.panel();
        let across = usize::from(self.chip.bits);
        let rows: Vec<u64> = if self.chip.kind == ChipKind::LedBar {
            vec![self.value(PinId::FIRST).unwrap_or_default()]
        } else {
            let keep = self.player.and_then(|player| player.circuit()?.keeps(self.shape.id));
            keep.map_or_else(|| vec![0; self.chip.ways()], |keep| keep.cells.clone())
        };
        for (row, value) in rows.into_iter().enumerate() {
            for column in 0..across {
                let is_on = value >> (across - 1 - column) & 1 == 1;
                let place = self.place(row * across + column);
                let place = place.shrink(YuragiCanvas::LIGHT_GAP * self.zoom);
                self.painter.rect_filled(place, place.width() / 2.0, self.light(is_on));
            }
        }
    }

    fn rgb(&self) {
        let most = (1_u64 << self.chip.bits) - 1;
        let light = |pin| {
            let value = self.value(pin).unwrap_or_default();
            u8::try_from(value * u64::from(u8::MAX) / most).unwrap_or(u8::MAX)
        };
        let [red, green, blue] = [PinId::FIRST, PinId::SECOND, PinId::CARRY].map(light);
        let color = match self.player {
            Some(_) => Color32::from_rgba_unmultiplied(red, green, blue, u8::MAX),
            None => self.colors.divider,
        };
        let line = Stroke::new(YuragiCanvas::OUTLINE * self.zoom.max(0.5), self.colors.text);
        self.painter.circle(self.screen.center(), self.screen.height() / 2.0, color, line);
    }

    /// A round box with a hole. The waves leave it while it sounds.
    fn buzzer(&self) {
        let center = self.screen.center();
        let most = self.screen.size().min_elem() / 2.0;
        let line = Stroke::new(YuragiCanvas::OUTLINE * self.zoom.max(0.5), self.colors.text);
        let body = most * YuragiCanvas::BUZZER_BODY;
        let is_on = self.value(PinId::FIRST) == Some(1);
        if is_on {
            let ctx = self.painter.ctx();
            // Still, for who wants less motion.
            let time = if YuragiMotion::is_reduced(ctx) { 0.5 } else { ctx.input(|one| one.time) };
            for wave in [0.0, 0.5] {
                let along = (time * YuragiMotion::BUZZER_WAVES + wave).fract() as f32;
                let color = self.colors.selection.gamma_multiply(1.0 - along);
                let radius = egui::lerp(body..=most, along);
                self.painter.circle_stroke(center, radius, Stroke::new(line.width, color));
            }
            ctx.request_repaint();
        }
        self.painter.circle(center, body, self.colors.surface, line);
        self.painter.circle_filled(center, body * YuragiCanvas::BUZZER_HOLE, self.light(is_on));
    }

    fn letters(&self) {
        self.panel();
        let keep = self.player.and_then(|player| player.circuit()?.keeps(self.shape.id));
        let lines = keep.map_or_else(Vec::new, |keep| Devices::lines(&keep.cells));
        for (row, line) in lines.iter().enumerate() {
            for (column, letter) in line.chars().enumerate() {
                let place = self.place(row * Chip::LETTERS[0] + column);
                self.word(place, letter, self.colors.text);
            }
        }
        // Where the next one goes.
        if let Some(last) = lines.last() {
            let column = last.chars().count().min(Chip::LETTERS[0] - 1);
            let place = self.place((lines.len() - 1) * Chip::LETTERS[0] + column);
            let line = Stroke::new(YuragiCanvas::OUTLINE * self.zoom, self.colors.selection);
            self.painter.line_segment([place.left_bottom(), place.right_bottom()], line);
        }
    }

    fn word(&self, place: Rect, word: impl ToString, color: Color32) {
        ChipPainter::words(self.painter, place, &word.to_string(), color, self.zoom);
    }

    fn keys(&self) {
        let circuit = self.player.and_then(Player::circuit);
        let keys = circuit.map_or(0, |circuit| circuit.keys(self.shape.id));
        let is_dip = self.chip.kind == ChipKind::Dip;
        let count = usize::from(if is_dip { self.chip.bits } else { Chip::KEYS });
        let line = Stroke::new(1.0, self.colors.border);
        for index in 0..count {
            // As in a number, the first bit is the one on the right.
            let bit = if is_dip { count - 1 - index } else { index };
            let is_down = keys >> bit & 1 == 1;
            let place = self.place(index).shrink(YuragiCanvas::LIGHT_GAP * self.zoom);
            let radius = YuragiRadius::CONTROL / 2.0 * self.zoom;
            let (fill, text) = if is_down {
                (self.colors.accent.rest, self.colors.accent.text)
            } else {
                (self.colors.surface, self.colors.text)
            };
            self.painter.rect(place, radius, fill, line, StrokeKind::Inside);
            if is_dip {
                // The knob is above when it is on, so the color is not alone.
                let knob = place.shrink(YuragiCanvas::LIGHT_GAP * 2.0 * self.zoom);
                let half = vec2(knob.width(), knob.height() / 2.0);
                let corner = if is_down { knob.min } else { knob.left_center() };
                self.painter.rect_filled(Rect::from_min_size(corner, half), radius / 2.0, text);
            } else {
                self.word(place, letters(index as u64, 4), text);
            }
        }
    }

    /// Rows of keys, and what waits to be taken.
    fn keyboard(&self) {
        let keep = self.player.and_then(|player| player.circuit()?.keeps(self.shape.id));
        let waits = keep.map(|keep| Devices::lines(&keep.cells).concat()).unwrap_or_default();
        self.panel();
        if !waits.is_empty() {
            let from = waits.chars().count().saturating_sub(YuragiCanvas::WAITING_LETTERS);
            let last: String = waits.chars().skip(from).collect();
            self.word(self.screen, last, self.colors.text);
            return;
        }
        let [across, down] = YuragiCanvas::KEYBOARD_KEYS;
        let size = self.screen.size() / vec2(f32::from(across), f32::from(down));
        for row in 0..down {
            for column in 0..across {
                let at = vec2(f32::from(column) * size.x, f32::from(row) * size.y);
                let key = Rect::from_min_size(self.screen.min + at, size);
                let key = key.shrink(YuragiCanvas::LIGHT_GAP * self.zoom);
                self.painter.rect_filled(
                    key,
                    YuragiCanvas::LIGHT_GAP * self.zoom,
                    self.colors.muted,
                );
            }
        }
    }

    /// What it is going to do, and what each register has.
    fn processor(&self, body: Rect) {
        let mut font = YuragiTypography::CAPTION.font();
        font.size *= self.zoom;
        let keep = self.player.and_then(|player| player.circuit()?.keeps(self.shape.id));
        let Some(processor) = keep.and_then(|keep| keep.processor.as_ref()) else { return };
        if font.size < YuragiCanvas::TEXT_VISIBLE {
            return;
        }
        let row = YuragiCanvas::CHIP_CARD_GAP * self.zoom;
        let middle =
            body.center_top() + vec2(0.0, YuragiCanvas::CHIP_HEADER * self.zoom + row / 2.0);
        let write = |index: f32, words: String, color| {
            let place = middle + vec2(0.0, index * row);
            self.painter.text(place, Align2::CENTER_CENTER, words, font.clone(), color);
        };
        let line = processor.next().map_or_else(String::new, |line| line.text.clone());
        write(0.0, line, self.colors.selection);
        let words: Vec<_> = Assembler::REGISTERS
            .iter()
            .zip(processor.registers)
            .map(|(name, value)| {
                [name.to_uppercase(), letters(value, self.chip.bits)].join(&' '.to_string())
            })
            .collect();
        for (index, pair) in (1_u8..).zip(words.chunks(2)) {
            write(f32::from(index), pair.join(&' '.to_string().repeat(3)), self.colors.text);
        }
    }
}
