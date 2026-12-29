fn split(img: image::DynamicImage, tiles_w: u32, tiles_h: u32) -> Vec<image::DynamicImage> {
    let mut tiles = Vec::new();
    let tile_w = img.width() / tiles_w;
    let tile_h = img.height() / tiles_h;
    for y in 0..(tiles_h - 1) {
        for x in 0..(tiles_w - 1) {
            tiles.push(img.crop_imm(x * tile_w, y * tile_h, tile_w, tile_h));
        }
    }
    tiles
}
