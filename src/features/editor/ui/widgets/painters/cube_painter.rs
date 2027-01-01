use std::collections::BTreeMap;
use std::sync::Arc;

use egui::{Context, Id, Painter, Rect, TextureHandle, TextureOptions, Vec2, pos2};

use super::super::super::super::data::models::{Cube, CubeKind, Diagram, ObjectId, Shape, Way};
use super::super::super::super::data::services::{CubeLook, CubePack, beside, cell_at};
use crate::core::theme::{YuragiCanvas, YuragiMotion};

/// The ones that were drawn already.
type Kept = BTreeMap<(CubeLook, bool), TextureHandle>;

/// The textures of the person.
#[derive(Clone, Default)]
struct Pack(Option<Arc<CubePack>>);

/// Paints the blocks with energy.
pub struct CubePainter;

/// Where the dust of the diagram that is seen goes on.
#[derive(Clone, Default)]
struct Links(Arc<BTreeMap<ObjectId, u8>>);

impl CubePainter {
    /// Looks at which cubes touch, before any of them is painted.
    pub fn look(ctx: &Context, diagram: &Diagram) {
        let cubes = diagram
            .shapes()
            .iter()
            .filter_map(|shape| Some((cell_at(shape.frame.min), (shape.id, shape.cube?))));
        let cells: BTreeMap<_, _> = cubes.collect();
        let links = cells.iter().filter(|(_, (_, cube))| cube.kind == CubeKind::Dust);
        let links = links.map(|(cell, (id, _))| {
            let ways = Way::ALL.into_iter().enumerate();
            let goes = ways.filter(|(_, way)| {
                cells.get(&beside(*cell, *way)).is_some_and(|(_, other)| joins(*other, *way))
            });
            (*id, goes.fold(0, |all, (index, _)| all | 1 << index))
        });
        let links = Links(Arc::new(links.collect()));
        ctx.data_mut(|data| data.insert_temp(Id::unique("yuragi_cube_links"), links));
    }

    /// From now on they have these textures, or the ones of the app.
    pub fn use_pack(ctx: &Context, pack: Option<Arc<CubePack>>) {
        let is_same = match (Self::pack(ctx), &pack) {
            (None, None) => true,
            (Some(was), Some(pack)) => Arc::ptr_eq(&was, pack),
            _ => false,
        };
        if !is_same {
            ctx.data_mut(|data| {
                data.insert_temp(Id::unique("yuragi_cube_pack"), Pack(pack));
                data.remove_temp::<Kept>(Id::unique("yuragi_cubes"));
            });
            ctx.request_repaint();
        }
    }

    pub fn pack(ctx: &Context) -> Option<Arc<CubePack>> {
        ctx.data(|data| data.get_temp::<Pack>(Id::unique("yuragi_cube_pack")))?.0
    }

    /// How a shape that is a cube looks now.
    pub fn texture(ctx: &Context, shape: &Shape) -> Option<TextureHandle> {
        let look = look_of(ctx, shape)?;
        Some(ready(ctx, look, false))
    }

    /// The head of a piston, that goes over the next cell.
    pub fn arm(painter: &Painter, shape: &Shape, frame: Rect) {
        let Some(cube) = shape.cube.filter(|cube| cube.kind.is_piston()) else { return };
        let ctx = painter.ctx();
        let id = Id::unique(("yuragi_piston", shape.id.0));
        let time = if YuragiMotion::is_reduced(ctx) { 0.0 } else { YuragiMotion::PISTON };
        let out = ctx.animate_bool_with_time(id, shape.is_on(), time);
        let Some(look) = look_of(ctx, shape).filter(|_| out > 0.0) else { return };
        let [x, y] = cube.way.step().map(|step| step as f32);
        let place = frame.translate(Vec2::new(x, y) * frame.size() * out);
        let arm = ready(ctx, look, true);
        let all = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        painter.image(arm.id(), place, all, YuragiCanvas::PICTURE_TINT);
    }
}

/// The dust goes on to what gives or takes the energy.
fn joins(other: Cube, way: Way) -> bool {
    match other.kind {
        CubeKind::Stone | CubeKind::Planks | CubeKind::Glass | CubeKind::Obsidian => false,
        CubeKind::Repeater => other.way == way || other.way == way.back(),
        CubeKind::Observer => other.way == way,
        _ => true,
    }
}

fn look_of(ctx: &Context, shape: &Shape) -> Option<CubeLook> {
    let cube = shape.cube?;
    let links = ctx.data(|data| data.get_temp::<Links>(Id::unique("yuragi_cube_links")));
    let links = links.and_then(|links| links.0.get(&shape.id).copied()).unwrap_or_default();
    let part = shape.level / Shape::FULL * f32::from(Cube::FULL);
    let level = part.round() as u8;
    Some(CubeLook::of(cube, level, links))
}

/// Each one is drawn once.
fn ready(ctx: &Context, look: CubeLook, is_arm: bool) -> TextureHandle {
    let id = Id::unique("yuragi_cubes");
    let key = (look, is_arm);
    if let Some(kept) =
        ctx.data(|data| data.get_temp::<Kept>(id).and_then(|all| all.get(&key).cloned()))
    {
        return kept;
    }
    let own = CubePainter::pack(ctx).and_then(|pack| pack.image(look, is_arm));
    let pixels = own.unwrap_or_else(|| if is_arm { look.arm() } else { look.pixels() });
    let new = ctx.load_texture("yuragi_cube", pixels, TextureOptions::NEAREST);
    ctx.data_mut(|data| data.get_temp_mut_or_default::<Kept>(id).insert(key, new.clone()));
    new
}
