use egui::Rect;
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{
    Cube, CubeKind, Diagram, ObjectId, Shape, ShapeKind, Way, corner_of,
};

/// A world drawn with letters, a cell in each two: what it is, and where its
/// front looks. `..` is an empty cell.
pub fn world(rows: &[&str]) -> Diagram {
    let mut diagram = Diagram::default();
    for (y, row) in rows.iter().enumerate() {
        for (x, pair) in row.split_whitespace().enumerate() {
            let mut letters = pair.chars();
            let kind = match letters.next().unwrap() {
                '.' => continue,
                'S' => CubeKind::Stone,
                'G' => CubeKind::Glass,
                'W' => CubeKind::Planks,
                'K' => CubeKind::WoodButton,
                'O' => CubeKind::Obsidian,
                'L' => CubeKind::Lever,
                'B' => CubeKind::StoneButton,
                'P' => CubeKind::Plate,
                'E' => CubeKind::Core,
                'T' => CubeKind::Torch,
                'd' => CubeKind::Dust,
                'R' => CubeKind::Repeater,
                'C' => CubeKind::Comparator,
                'V' => CubeKind::Observer,
                'l' => CubeKind::Lamp,
                'p' => CubeKind::Piston,
                's' => CubeKind::StickyPiston,
                'n' => CubeKind::Note,
                'D' => CubeKind::Door,
                'X' => CubeKind::Bomb,
                other => panic!("there is no cube {other}"),
            };
            let mut cube = Cube::new(kind);
            for letter in letters {
                match letter {
                    '>' => cube.way = Way::Right,
                    '<' => cube.way = Way::Left,
                    '^' => cube.way = Way::Up,
                    'v' => cube.way = Way::Down,
                    '-' => cube.subtracts = true,
                    digit => cube.delay = digit.to_digit(10).unwrap() as u8,
                }
            }
            put(&mut diagram, cube, [x as i32, y as i32]);
        }
    }
    diagram
}

pub fn put(diagram: &mut Diagram, cube: Cube, cell: [i32; 2]) -> ObjectId {
    let frame = Rect::from_min_size(corner_of(cell), Cube::size());
    let id = diagram.add(ShapeKind::Cube, frame, YuragiSwatch::default());
    let shape = diagram.shape_mut(id).unwrap();
    shape.cube = Some(cube);
    shape.level = if cube.is_lit() { Shape::FULL } else { 0.0 };
    id
}
