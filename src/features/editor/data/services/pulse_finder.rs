//! Finds where a song is tapped with the foot.

use std::sync::Arc;

use super::super::models::Wave;

/// How many times in a second it is looked at.
const LOOKS: usize = 100;
/// The shortest and the longest time between two pulses, in looks.
const BETWEEN: [usize; 2] = [30, 100];
/// The time that a person taps by nature, and how far from it others go.
const USUAL: f32 = 50.0;
const SPREAD: f32 = 1.0;
/// How much of each sample goes to the low sounds, as the one of a drum.
const LOW: f32 = 0.02;
/// Weak sounds count too, and the strong ones not so much more.
const SOFT: f32 = 1000.0;
/// How much it costs to leave the rhythm.
const TIGHT: f32 = 60.0;
/// The looks at each side that say how strong something is for its place.
const AROUND: usize = 40;

pub struct PulseFinder;

impl PulseFinder {
    /// The seconds of each pulse. None when nothing is heard to repeat.
    #[must_use]
    pub fn find(wave: &Wave) -> Arc<[f32]> {
        let strikes = strikes(wave);
        let Some(period) = period(&strikes) else { return Arc::default() };
        let all = along(&strikes, period);
        all.into_iter().map(|look| look as f32 / LOOKS as f32).collect()
    }

    /// How many there are in a minute.
    #[must_use]
    pub fn pace(pulses: &[f32]) -> Option<f32> {
        let mut steps: Vec<_> = pulses.windows(2).map(|pair| pair[1] - pair[0]).collect();
        steps.sort_by(f32::total_cmp);
        // The one of the middle of them all: a strange one changes nothing.
        let (few, more) = (steps.len() / 4, steps.len() - steps.len() / 4);
        let middle = steps.get(few..more).filter(|middle| !middle.is_empty())?;
        let usual = middle.iter().sum::<f32>() / middle.len() as f32;
        Some(usual).filter(|usual| *usual > 0.0).map(|usual| 60.0 / usual)
    }
}

/// How much something new is heard at each look.
fn strikes(wave: &Wave) -> Vec<f32> {
    let sides = wave.sides.max(1);
    let long = (wave.rate as usize / LOOKS).max(1);
    let (mut low, mut was) = (0.0_f32, [0.0_f32; 2]);
    let mut all = Vec::with_capacity(wave.frames() / long + 1);
    for look in wave.samples.chunks(long * sides) {
        let mut heard = [0.0_f32; 2];
        for frame in look.chunks(sides) {
            let sum: f32 = frame.iter().map(|one| f32::from(*one) / Wave::LOUDEST).sum();
            let one = sum / sides as f32;
            low += (one - low) * LOW;
            heard[0] += low * low;
            heard[1] += (one - low) * (one - low);
        }
        let now = heard.map(|one| (one / long as f32 * SOFT).ln_1p());
        let new = now.iter().zip(was).map(|(now, was)| (now - was).max(0.0));
        all.push(new.sum::<f32>());
        was = now;
    }
    // Only what is over what is usual there.
    let over = |index: usize| {
        let near = &all[index.saturating_sub(AROUND)..(index + AROUND).min(all.len())];
        (all[index] - near.iter().sum::<f32>() / near.len() as f32).max(0.0)
    };
    let mut over: Vec<_> = (0..all.len()).map(over).collect();
    let power = over.iter().map(|one| one * one).sum::<f32>() / over.len().max(1) as f32;
    if power > f32::EPSILON {
        for one in &mut over {
            *one /= power.sqrt();
        }
    } else {
        over.clear();
    }
    over
}

/// The looks between two pulses: after that time, it sounds the same again.
fn period(strikes: &[f32]) -> Option<usize> {
    let [least, most] = BETWEEN;
    if strikes.len() < most * 2 {
        return None;
    }
    let same = |lag: usize| {
        let pairs = strikes.iter().zip(&strikes[lag..]);
        pairs.map(|(one, other)| one * other).sum::<f32>() / (strikes.len() - lag) as f32
    };
    let score = |lag: usize| {
        let away = (lag as f32 / USUAL).log2() / SPREAD;
        // It is also the same two and four times later.
        let more = [2, 4].into_iter().filter(|times| lag * times < strikes.len());
        let more: f32 = more.map(|times| same(lag * times)).sum();
        (same(lag) + more) * (-away * away / 2.0).exp()
    };
    let scores = (least..=most).map(|lag| (lag, score(lag)));
    let (best, high) = scores.max_by(|one, other| one.1.total_cmp(&other.1))?;
    (high > f32::EPSILON).then_some(best)
}

/// The way through the strikes that is strong and keeps the time.
fn along(strikes: &[f32], period: usize) -> Vec<usize> {
    let (near, far) = (period / 2, period * 2);
    let mut total: Vec<f32> = Vec::with_capacity(strikes.len());
    let mut before: Vec<Option<usize>> = Vec::with_capacity(strikes.len());
    for (look, strike) in strikes.iter().enumerate() {
        let ones = look.saturating_sub(far)..(look + 1).saturating_sub(near);
        let ones = ones.map(|one| {
            let away = ((look - one) as f32 / period as f32).ln();
            (one, total[one] - TIGHT * away * away)
        });
        let best = ones.max_by(|one, other| one.1.total_cmp(&other.1));
        let best = best.filter(|(_, score)| *score > 0.0);
        total.push(strike + best.map_or(0.0, |(_, score)| score));
        before.push(best.map(|(one, _)| one));
    }
    let last = strikes.len().saturating_sub(period);
    let ends = (last..strikes.len()).max_by(|one, other| total[*one].total_cmp(&total[*other]));
    let mut place = ends;
    let mut all = Vec::new();
    while let Some(look) = place {
        all.push(look);
        place = before[look];
    }
    all.reverse();
    // Before the song begins and after it ends, nobody taps.
    let is_heard = |look: &usize| {
        let near = look.saturating_sub(2)..(look + 3).min(strikes.len());
        strikes[near].iter().any(|one| *one > 0.5)
    };
    let first = all.iter().position(is_heard).unwrap_or(all.len());
    let end = all.iter().rposition(is_heard).map_or(first, |end| end + 1);
    all[first..end].to_vec()
}
