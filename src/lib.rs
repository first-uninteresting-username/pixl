use image::{DynamicImage, GenericImageView, Pixel, Rgb};

use crate::convert::Oklab;

mod convert;

fn split(img: DynamicImage, tiles_w: u32, tiles_h: u32) -> Vec<DynamicImage> {
    let mut tiles = Vec::new();
    let tile_w = img.width() / tiles_w;
    let tile_h = img.height() / tiles_h;
    for y in 0..(tiles_h) {
        for x in 0..(tiles_w) {
            tiles.push(img.crop_imm(x * tile_w, y * tile_h, tile_w, tile_h));
        }
    }
    tiles
}

fn image_to_pixel_list(img: DynamicImage) -> Vec<Rgb<u8>> {
    let mut list = Vec::new();
    for p in img.pixels() {
        let pixel = p.2;
        if pixel.0[3] > 128 {
            list.push(pixel.to_rgb());
        }
    }
    list
}

fn distance_to_average(average: Oklab, p: Oklab) -> f64 {
    let mut distance = 0.0_f64;
    distance += (average.l - p.l).powi(2) as f64;
    distance += (average.a - p.a).powi(2) as f64;
    distance += (average.b - p.b).powi(2) as f64;
    distance
}

fn closest_distance(px: Vec<Rgb<u8>>) -> Rgb<u8> {
    if px.len() == 0 {
        return Rgb([255, 255, 255]);
    }
    let mut total = convert::Oklab {
        l: 0.0,
        a: 0.0,
        b: 0.0,
    };

    for p in &px {
        let ok = convert::rgb_to_oklab(*p);
        total.l += ok.l;
        total.a += ok.a;
        total.b += ok.b;
    }

    let average = convert::Oklab {
        l: total.l / px.len() as f32,
        a: total.a / px.len() as f32,
        b: total.b / px.len() as f32,
    };

    let mut closest = Rgb([0, 0, 0]);
    let mut closest_distance = 10000000.0_f64;

    for p in &px {
        let p_ok = convert::rgb_to_oklab(*p);
        let dis = distance_to_average(average, p_ok);
        if dis < closest_distance {
            closest_distance = dis;
            closest = *p;
        }
    }
    closest
}

fn most_common(px: Vec<Rgb<u8>>) -> Rgb<u8> {
    // for pixel
    // get rgb
    // shift 4 bits right
    // bucket
    //
    // construct an image from all pixels from the biggest bucket
    // pass to closest_distance
    todo!()
}
