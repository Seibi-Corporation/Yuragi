use egui::Pos2;

/// Where two lines that start together go apart.
pub struct Fork;

impl Fork {
    /// Two points this near are the same.
    const NEAR: f32 = 1.0;

    /// Nothing when they go apart from the start, or never do.
    #[must_use]
    pub fn of(one: &[Pos2], two: &[Pos2]) -> Option<Pos2> {
        let start = *one.first()?;
        if start.distance(*two.first()?) > Self::NEAR {
            return None;
        }
        let mut last = start;
        for index in 1..one.len().min(two.len()) {
            let (a, b) = (one[index], two[index]);
            if a.distance(b) <= Self::NEAR {
                last = a;
                continue;
            }
            let ways = [a, b].map(|point| (point - last).normalized());
            if ways[0].dot(ways[1]) > 0.5 {
                // One goes on straight where the other one turns or ends.
                let a_is_near = a.distance(last) < b.distance(last);
                let (route, point) = if a_is_near { (one, a) } else { (two, b) };
                return (index + 1 < route.len()).then_some(point);
            }
            return (last.distance(start) > Self::NEAR).then_some(last);
        }
        None
    }
}
