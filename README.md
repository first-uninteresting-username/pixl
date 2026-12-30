# pixl

Rust CLI for converting images into pixel art.

## About

It offers 2 methods of conversion.

`MostCommon` works best for images with flat colors:

![The Great Wave off Kanagawa shown three times: the original, the closest method with softer blended colors, and the most-common method with flatter colors and sharper edges](docs/comparison/wave-comparison.png)

`Closest` works better for images with lots of similiar colors:

![The Fighting Temeraire shown three times: the original, the closest method with smooth sky gradients, and the most-common method with a patchier sky](docs/comparison/temeraire-comparison.png)

## Features

- 2 different methods of conversion
- OKlab instead of RGB

## Usage

```bash
pixl --help
Turn an image into pixel art of a chosen size

Usage: pixl [OPTIONS] --width <WIDTH> --height <HEIGHT> --output <OUTPUT> <FILE>

Arguments:
  <FILE>
          File to pixelize

Options:
  -w, --width <WIDTH>
          Width of output in pixels

  -H, --height <HEIGHT>
          Height of output in pixels

  -o, --output <OUTPUT>
          Output file path

      --method <METHOD>
          Method of conversion

          Closest picks the pixel nearest the average of the whole tile, works best for images with lots of similiar colors and gradients

          MostCommon picks the pixel nearest the average of the biggest group of similiar colors, works best for images with flat colors and pronounced borders

          [default: most-common]
          [possible values: closest, most-common]

  -h, --help
          Print help (see a summary with '-h')
```

## Running

Use the [cargo crate](https://crates.io/crates/pixl-cli) or download from [gh releases](https://github.com/first-uninteresting-username/pixl/releases/latest).

## Developement

This project uses [devenv](https://devenv.sh) for its development environment.

```bash
git clone https://github.com/first-uninteresting-username/pixl
cd pixl
devenv shell
```

In order to release, run:

```bash
# Or minor/major instead of patch
cargo release patch --execute
```

## Built with

- Rust with `image` and `clap` crates

## AI usage

- `AGENTS.md` is AI written
- `devenv.nix` is AI written
- Conversion from rgb to oklab is partly AI written

## Credits

- Björn Ottosson for oklab

## License

This project is licensed under the [GNU GPL v3.0](LICENSE).
