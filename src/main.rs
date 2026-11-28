mod parser;
use std::{
    fs::File,
    io::{self, Write},
    path::PathBuf,
};

use clap::Parser;
use image::ImageReader;
use parser::{Cli, Commands};

use anyhow::{Result, anyhow};
use terminal_size::{Height, Width, terminal_size};

static DENSITY_BYTES: &[u8] =
    b"$@B%8&WM#*oahkbdpqwmZO0QLCJUYXzcvunxrjft/\\|()1{}[]?-_+~<>i!lI;:,\"^`'. ";

// Build lookup table in compile time.
const fn build_lut() -> [u8; 256] {
    let mut lut = [0u8; 256];
    let mut i = 0;
    while i < 256 {
        let index = (i * DENSITY_BYTES.len()) / 256;
        lut[i] = DENSITY_BYTES[index];
        i += 1
    }
    lut
}

const BRIGHTNESS_LUT: [u8; 256] = build_lut();

fn get_density_char(brightness: u8) -> char {
    BRIGHTNESS_LUT[255 - (brightness as usize)] as char
}

fn image_to_ascii(path: PathBuf, width: u32, height: u32) -> Result<String> {
    let img = ImageReader::open(path)?.decode()?.grayscale();

    // Resizes accordingly to fit frame.
    let target_w = u32::from(width);
    let target_h = u32::from(height);
    let aspect_ratio = img.height() as f32 / img.width() as f32;

    let mut new_w = target_w;
    let mut new_h = ((target_w as f32 * aspect_ratio) * 0.5) as u32;

    if new_h > target_h {
        new_h = target_h;
        new_w = ((target_h as f32 / aspect_ratio) * 2.0) as u32;
    }

    let gray_img = img
        .resize_exact(new_w, new_h, image::imageops::FilterType::Triangle)
        .to_luma8();

    let mut output = String::with_capacity(((new_w + 1) * new_h) as usize);

    for row in gray_img.rows() {
        for pixel in row {
            let [brightness] = pixel.0;
            output.push(get_density_char(brightness));
        }
        output.push('\n');
    }
    Ok(output)
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Terminal { input } => {
            let (Width(width), Height(height)) =
                terminal_size().ok_or_else(|| anyhow!("Couldn't get terminal size."))?;

            let output = image_to_ascii(input, width as u32, height as u32)?;

            // Print everything at once
            let mut stdout = io::stdout().lock();
            stdout.write_all(output.as_bytes())?;
            stdout.flush()?;
        }
        Commands::File {
            input,
            output,
            height,
            width,
        } => {
            let mut file = File::create(output)?;

            let output = image_to_ascii(input, width, height)?;
            file.write_all(output.as_bytes())?;
        }
    }

    Ok(())
}
