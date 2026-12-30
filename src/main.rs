use clap::{Parser, ValueEnum};

use image::RgbImage;

#[derive(Clone, Copy, ValueEnum)]
enum Method {
    Closest,
    MostCommon,
}

/// Turn an image into pixel art of a chosen size
#[derive(Parser)]
struct Args {
    /// File to pixelize
    file: String,

    /// Width of output in pixels
    #[arg(short, long, value_parser = clap::value_parser!(u32).range(1..))]
    width: u32,

    /// Height of output in pixels
    #[arg(short = 'H', long, value_parser = clap::value_parser!(u32).range(1..))]
    height: u32,

    /// Output file path
    #[arg(short, long)]
    output: String,

    /// Method of conversion
    ///
    /// Closest picks the pixel nearest the average of the whole tile,
    /// works best for images with lots of similiar colors and gradients
    ///
    /// MostCommon picks the pixel nearest the average of the biggest group of similiar colors,
    /// works best for images with flat colors and pronounced borders
    #[arg(long, value_enum, default_value_t = Method::MostCommon)]
    method: Method,
}

fn main() {
    let args = Args::parse();
    let img = image::open(args.file).expect("failed opening the image");

    let tiles = pixl::split(img, args.width, args.height);
    let mut canvas = RgbImage::new(args.width, args.height);
    for (i, tile) in tiles.into_iter().enumerate() {
        let im = pixl::image_to_pixel_list(tile);
        let color = match args.method {
            Method::MostCommon => pixl::most_common(im),
            Method::Closest => pixl::closest_distance(im),
        };
        canvas.put_pixel(i as u32 % args.width, i as u32 / args.width, color);
    }
    canvas.save(args.output).expect("failed saving the image");
}
