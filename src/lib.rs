use image::{GenericImageView, Pixel};

mod convert;

fn split(img: image::DynamicImage, tiles_w: u32, tiles_h: u32) -> Vec<image::DynamicImage> {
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

fn image_to_pixel_list(img: image::DynamicImage) -> Vec<image::Rgb<u8>> {
    let mut list = Vec::new();
    for p in img.pixels() {
        let pixel = p.2;
        if pixel.0[3] > 128 {
            list.push(pixel.to_rgb());
        }
    }
    list
}

fn closest_distance(px: Vec<image::Rgb<u8>>) -> image::Rgb<u8> {
    // for pixel
    for p in px {
        // get rgb
        // convert to oklab
        // add values to average
    }

    //
    // second pass
    // calculate sum of squares of distance to average
    // keep lowest
    // return lowest
    todo!()
}

fn most_common(px: Vec<image::Rgb<u8>>) -> image::Rgb<u8> {
    // for pixel
    // get rgb
    // shift 4 bits right
    // bucket
    //
    // construct an image from all pixels from the biggest bucket
    // pass to closest_distance
    todo!()
}
