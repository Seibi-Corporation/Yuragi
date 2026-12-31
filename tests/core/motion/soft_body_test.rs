use egui::vec2;
use yuragi::core::motion::SoftBody;

const FRAME: f32 = 1.0 / 60.0;

#[test]
fn it_gets_longer_where_it_goes_and_narrower_across() {
    let mut body = SoftBody::default();
    (0..20).for_each(|_| body.go_on(vec2(5.0, 0.0), FRAME));
    assert!(body.scale().x > 1.1 && body.scale().y < 0.9, "{body:?}");
    assert!(body.moved(vec2(1.0, 0.0)).x > 1.1);

    let mut body = SoftBody::default();
    (0..20).for_each(|_| body.go_on(vec2(4.0, 4.0), FRAME));
    let (along, across) = (body.moved(vec2(1.0, 1.0)), body.moved(vec2(1.0, -1.0)));
    assert!(along.length() > 1.1 * across.length(), "in a slanted way too: {body:?}");
}

#[test]
fn it_squashes_when_it_stops_and_comes_to_rest() {
    let mut body = SoftBody::default();
    (0..20).for_each(|_| body.go_on(vec2(6.0, 0.0), FRAME));
    let mut least = f32::INFINITY;
    let mut frames = 0;
    while !body.is_still() {
        body.go_on(vec2(0.0, 0.0), FRAME);
        least = least.min(body.scale().x);
        frames += 1;
        assert!(frames < 120, "it never rests");
    }
    assert!(least < 0.97, "{least}");
}

#[test]
fn no_speed_and_no_slow_frame_break_it() {
    let mut body = SoftBody::default();
    for (travel, seconds) in [(1e6, 1.0), (-1e6, 0.2), (3.0, 0.0), (1e6, 0.001)] {
        (0..50).for_each(|_| body.go_on(vec2(travel, travel), seconds));
        let scale = body.scale();
        assert!(scale.x > 0.6 && scale.x < 1.4 && scale.y > 0.6, "{scale:?}");
        assert!(body.moved(vec2(1.0, 1.0)).length() < 2.0);
    }
}
