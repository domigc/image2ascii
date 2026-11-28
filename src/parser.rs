use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(author, version, about = "Image-to-ascii utility")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(clap::Subcommand, Debug)]
pub enum Commands {
    #[command(about = "Output image to terminal.")]
    Terminal { input: PathBuf },
    #[command(about = "Output image to a file with a given width and height")]
    File {
        input: PathBuf,

        #[arg(short, long, help = "Output file")]
        output: PathBuf,

        #[arg(long, help = "Image output height")]
        height: u32,

        #[arg(long, help = "Image output width")]
        width: u32,
    },
}
