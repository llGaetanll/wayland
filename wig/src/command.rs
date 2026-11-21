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
}
