use std::path::PathBuf;

use clap::Subcommand;

#[derive(Subcommand)]
pub enum Command {
    Svg {
        #[arg(default_value = "wig.svg")]
        path: PathBuf,
    },
    Compare {
        #[arg(default_value = "compare")]
        dir: PathBuf,
    },
    Animate {
        #[arg(default_value = "animate")]
        dir: PathBuf,
    },
    Render {
        path: PathBuf,
        #[arg(long, default_value = "main")]
        entry: String,
        #[arg(long)]
        svg: Option<PathBuf>,
    },
}
