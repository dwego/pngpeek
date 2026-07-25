use clap::Parser;
use std::path::PathBuf;
use std::fs::File;
use std::io;
use pngpeek::png::Png;

#[derive(Parser)]
struct Args {
    path: PathBuf
}

fn main() -> io::Result<()>{

    let args = Args::parse();

    let file = File::open(args.path);
    let mut png = Png { file: file? };

    if png.is_valid_png()? {
        println!("PNG válido");
    } else {
        println!("Assinatura PNG inválida");
    }

    Ok(())
}
