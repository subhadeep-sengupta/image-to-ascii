use std::{env, path::Path};

use image::{
    GenericImageView,
    imageops::FilterType::{self},
};

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <image_path>[width]", args[0]);
        eprintln!("Example: {} photo.jpeg 100", args[0]);
    }

    println!("{}", args.len());

    let path = Path::new(&args[1]);

    println!("{:?}", path);
    let target_width = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(80);

    let img = image::open(path).expect("Failed to open the Image");

    let (ori_h, ori_w) = img.dimensions();

    let target_height = ((ori_h as f32 / ori_w as f32) * target_width as f32 * 0.5) as u32;

    let resized_img = img.resize_exact(target_width, target_height, FilterType::Nearest);
    println!("{} {}", ori_h, target_height);
}
