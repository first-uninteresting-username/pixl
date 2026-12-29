use image::Rgb;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Oklab {
    pub l: f32,
    pub a: f32,
    pub b: f32,
}

// https://bottosson.github.io/posts/colorwrong/
fn rgb_inv(x: f64) -> f64 {
    if x >= 0.04045 {
        return ((x + 0.055) / (1.0 + 0.055)).powf(2.4);
    } else {
        return x / 12.92;
    }
}

// https://bottosson.github.io/posts/oklab/#converting-from-linear-srgb-to-oklab
pub fn rgb_to_oklab(rgb: Rgb<u8>) -> Oklab {
    let (mut r, mut g, mut b): (f64, f64, f64) = (0.0, 0.0, 0.0);

    // probably could be done with a map, but idk how
    for i in 0..rgb.0.len() {
        let mut c = rgb.0[i] as f64;
        c = c / 255.0;
        let inv = rgb_inv(c);

        match i {
            0 => r = inv,
            1 => g = inv,
            2 => b = inv,
            _ => unreachable!(),
        }
    }

    // AI Written start
    let l = 0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b;
    let m = 0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b;
    let s = 0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b;

    let l = l.cbrt();
    let m = m.cbrt();
    let s = s.cbrt();

    Oklab {
        l: (0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s) as f32,
        a: (1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s) as f32,
        b: (0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s) as f32,
    }
    // AI written end
}
