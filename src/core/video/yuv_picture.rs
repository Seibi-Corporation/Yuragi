use egui::Color32;
use openh264::formats::YUVSource;

/// A picture as the videos keep it: how bright each pixel is, and the color of
/// each four.
#[derive(Debug, Clone)]
pub struct YuvPicture {
    width: usize,
    height: usize,
    light: Vec<u8>,
    blue: Vec<u8>,
    red: Vec<u8>,
}

/// The numbers of the standard of high definition, times 65536.
const LIGHT: [i32; 3] = [11_966, 40_254, 4_064];
const BLUE: [i32; 3] = [-6_596, -22_189, 28_785];
const RED: [i32; 3] = [28_785, -26_145, -2_640];
const SHIFT: i32 = 16;
const HALF: i32 = 1 << (SHIFT - 1);

impl YuvPicture {
    /// Both sizes are even.
    pub fn new([width, height]: [usize; 2]) -> Self {
        let color = width / 2 * (height / 2);
        let light = vec![0; width * height];
        Self { width, height, light, blue: vec![0; color], red: vec![0; color] }
    }

    pub fn fill(&mut self, pixels: &[Color32]) {
        for (light, pixel) in self.light.iter_mut().zip(pixels) {
            *light = part(LIGHT, sum(&[*pixel]), 0, 16);
        }
        let half = self.width / 2;
        let pairs = pixels.chunks_exact(self.width * 2);
        let colors = self.blue.chunks_exact_mut(half).zip(self.red.chunks_exact_mut(half));
        for (rows, (blue, red)) in pairs.zip(colors) {
            let (top, bottom) = rows.split_at(self.width);
            let four = top.as_chunks::<2>().0.iter().zip(bottom.as_chunks::<2>().0);
            for ((top, bottom), (blue, red)) in four.zip(blue.iter_mut().zip(red)) {
                let all = sum(&[top[0], top[1], bottom[0], bottom[1]]);
                *blue = part(BLUE, all, 2, 128);
                *red = part(RED, all, 2, 128);
            }
        }
    }
}

fn sum(pixels: &[Color32]) -> [i32; 3] {
    pixels.iter().fold([0; 3], |all, one| {
        [all[0] + i32::from(one.r()), all[1] + i32::from(one.g()), all[2] + i32::from(one.b())]
    })
}

/// `twos` is how many times the sum was doubled.
fn part(by: [i32; 3], color: [i32; 3], twos: i32, zero: i32) -> u8 {
    let sum = by[0] * color[0] + by[1] * color[1] + by[2] * color[2];
    let value = ((sum + (HALF << twos)) >> (SHIFT + twos)) + zero;
    value.clamp(0, i32::from(u8::MAX)) as u8
}

impl YUVSource for YuvPicture {
    fn dimensions(&self) -> (usize, usize) {
        (self.width, self.height)
    }

    fn strides(&self) -> (usize, usize, usize) {
        (self.width, self.width / 2, self.width / 2)
    }

    fn y(&self) -> &[u8] {
        &self.light
    }

    fn u(&self) -> &[u8] {
        &self.blue
    }

    fn v(&self) -> &[u8] {
        &self.red
    }
}
