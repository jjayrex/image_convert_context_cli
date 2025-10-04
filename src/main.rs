use anyhow::{bail, Context, Result};
use image::{self, ImageFormat};
use std::{env, fs, io::{self, Write}, path::{Path, PathBuf}};

fn main() -> Result<()> {
    let mut args: Vec<String> = env::args().collect();
    args.remove(0); // drop exe path

    if args.is_empty() {
        eprintln!("Usage: img-convert-cli <file1> [file2 file3 ...]");
        eprintln!("(When used from the context menu, the file path(s) are passed automatically.)");
        std::process::exit(1);
    }

    // Ask once for target format
    let target = ask_target_format()?;
    let fmt = match normalize_ext(&target).as_str() {
        "png"  => ImageFormat::Png,
        "jpg" | "jpeg" => ImageFormat::Jpeg,
        "bmp"  => ImageFormat::Bmp,
        "webp" => ImageFormat::WebP,
        "ico"  => ImageFormat::Ico,
        "gif"  => ImageFormat::Gif,
        other  => {
            eprintln!("Unsupported format: {}", other);
            std::process::exit(2);
        }
    };

    for item in args {
        if let Err(e) = convert(&item, fmt) {
            eprintln!("✖ Failed: {} -> {}", item, e);
        } else {
            println!("✔ Converted: {}", item);
        }
    }

    Ok(())
}

fn ask_target_format() -> Result<String> {
    print!("Convert to format [png|jpg|jpeg|bmp|ico|webp|gif]: ");
    io::stdout().flush().ok();
    let mut s = String::new();
    io::stdin().read_line(&mut s).context("reading input")?;
    let s = s.trim().to_string();
    if s.is_empty() { bail!("no format entered"); }
    Ok(s)
}

fn normalize_ext(s: &str) -> String {
    s.trim().trim_start_matches('.').to_ascii_lowercase()
}

fn convert(input: &str, fmt: ImageFormat) -> Result<()> {
    let in_path = Path::new(input);
    if !in_path.exists() {
        bail!("input path does not exist");
    }

    // Build the output path with same stem, new extension.
    let mut out_path = PathBuf::from(in_path);
    let new_ext = ext_for(fmt);
    out_path.set_extension(new_ext);

    // If target is same as source extension, warn but continue
    if in_path.extension().and_then(|e| e.to_str()).map(|e| normalize_ext(e)) == Some(new_ext.to_string()) {
        eprintln!("Note: {} already has .{} extension — overwriting.", in_path.display(), new_ext);
    }

    // Overwrite prompt if exists
    if out_path.exists() {
        print!("{} exists. Overwrite? [y/N] ", out_path.display());
        io::stdout().flush().ok();
        let mut s = String::new();
        io::stdin().read_line(&mut s)?;
        if !matches!(s.chars().next().map(|c| c.to_ascii_lowercase()), Some('y')) {
            bail!("user cancelled");
        }
        fs::remove_file(&out_path).ok();
    }

    // Load once
    let img = image::open(in_path).with_context(|| format!("decoding {:?}", in_path))?;

    // ICO: write a multi-size icon using the `ico` crate (better Windows compatibility)
    // if fmt == ImageFormat::Ico {
    //     save_ico_multi(&img, &out_path)?;
    //     return Ok(());
    // }

    // Other formats: let `image` handle it
    img.save_with_format(&out_path, fmt)
        .with_context(|| format!("encoding {:?}", out_path))?;

    Ok(())
}

fn ext_for(fmt: ImageFormat) -> &'static str {
    match fmt {
        ImageFormat::Png  => "png",
        ImageFormat::Jpeg => "jpg",
        ImageFormat::Bmp  => "bmp",
        ImageFormat::WebP => "webp",
        ImageFormat::Ico  => "ico",
        ImageFormat::Gif  => "gif",
        _ => "img",
    }
}

// Nice multi-size ICO for Windows: 256, 128, 64, 48, 32, 16
// fn save_ico_multi(img: &DynamicImage, out_path: &Path) -> Result<()> {
//     use ico::{IconDir, IconDirEntry, IconImage, ResourceType};
//     use image::imageops::FilterType;
//
//     let mut dir = IconDir::new(ResourceType::Icon);
//     for &size in &[256u32, 128, 64, 48, 32, 16] {
//         let resized = img.clone().resize_exact(size, size, FilterType::Lanczos3).into_rgba8();
//         let icon_img = IconImage::from_rgba_data(size, size, resized.into_raw());
//         dir.add_entry(IconDirEntry::encode(&icon_img)?);
//     }
//     let file = std::fs::File::create(out_path)?;
//     dir.write(file)?;
//     Ok(())

