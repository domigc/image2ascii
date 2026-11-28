# image2ascii

A small utility that converts images to ASCII art.

## Install

```sh
cargo build --release
cargo install --path .
```

## Usage

```sh
image2ascii terminal path/to/image.png
```

Render an image to the terminal using the current terminal size.

```sh
image2ascii file path/to/image.png --output ascii.txt --width 80 --height 40
```

Render an image to a file with a given width and height.

## License

MIT