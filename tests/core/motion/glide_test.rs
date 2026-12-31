use yuragi::core::motion::Glide;

#[test]
fn it_arrives_and_never_goes_past() {
    let mut glide = Glide::<1>::default();
    glide.push([100.0]);
    let mut last = 100.0;
    let mut frames = 0;
    while !glide.has_arrived() {
        glide.go_on(1.0 / 60.0);
        let [away] = glide.away();
        assert!((-0.001..=last).contains(&away), "{away} after {last}");
        last = away;
        frames += 1;
        assert!(frames < 60, "it is too slow");
    }
}

#[test]
fn a_screen_of_60_and_one_of_144_show_the_same() {
    let after = |frames: u16| {
        let mut glide = Glide::<2>::default();
        glide.push([80.0, -30.0]);
        (0..frames).for_each(|_| glide.go_on(0.1 / f32::from(frames)));
        glide.away()
    };
    let [slow, fast] = [after(6), after(144)];
    assert!((slow[0] - fast[0]).abs() < 0.05 && (slow[1] - fast[1]).abs() < 0.05);
}

#[test]
fn a_new_place_half_way_does_not_make_it_jump() {
    let mut glide = Glide::<1>::default();
    glide.push([100.0]);
    let mut place = 100.0;
    let mut end = 0.0;
    let mut steps = Vec::new();
    for frame in 0..60 {
        if frame == 4 {
            // The end goes from 0 to 300.
            end = 300.0;
            glide.push([-300.0]);
        }
        glide.go_on(1.0 / 60.0);
        let now = end + glide.away()[0];
        steps.push(now - place);
        place = now;
    }
    let turns = steps.windows(2).map(|pair| (pair[1] - pair[0]).abs());
    assert!(turns.fold(0.0, f32::max) < 60.0, "{steps:?}");
    assert!((place - 300.0).abs() < 0.1);
}
