use std::{hint::black_box, time::Instant};
use image::{Rgb, RgbImage, ImageFormat};

fn main() {
    let formats = [ImageFormat::Png, ImageFormat::Jpeg, ImageFormat::WebP, ImageFormat::Bmp, ImageFormat::Tiff, ImageFormat::OpenExr];
    let generate = std::env::args().nth(1).as_deref() == Some("generate");
    for fmt in formats {
        let ext = fmt.extensions_str()[0];
        let path = format!("decoder-study/sample.{ext}");
        if generate {
            let pixels = RgbImage::from_fn(1280, 720, |x, y| Rgb([(x * 3 / 7) as u8, (y / 2 + x / 11) as u8, (x ^ y / 3) as u8]));
            if fmt == ImageFormat::OpenExr {image::DynamicImage::ImageRgb8(pixels).to_rgb32f().save(&path).unwrap()} else {pixels.save(&path).unwrap()}
            continue;
        }
        let bytes = std::fs::read(&path).unwrap();
        for trial in 0..5 {
            for from_file in [true, false] {
                let start = Instant::now();
                let pixels = if from_file {image::open(&path)} else {image::load_from_memory_with_format(&bytes,fmt)}.unwrap();
                black_box(&pixels);
                let micros=start.elapsed().as_micros();
                println!("{ext},{trial},{from_file},{micros},{}", pixels.as_bytes().iter().map(|b|u64::from(*b)).sum::<u64>());
            }
        }
    }
}
