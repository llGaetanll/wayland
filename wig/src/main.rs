mod args;
mod command;
mod demo;

use std::path::Path;

use clap::Parser;
use tracing::error;
use tracing::info;
use wig::Backend;
use wig::GtkBackend;
use wig::SvgBackend;

use crate::args::Args;
use crate::command::Command;
use crate::demo::opening;

const FRAMES: usize = 11;

fn main() {
    tracing_subscriber::fmt().init();

    match Args::parse().command {
        Some(Command::Svg { path }) => SvgBackend::new(path).render(&opening().sample(0.0)),
        Some(Command::Compare { dir }) => compare(&dir),
        Some(Command::Animate { dir }) => animate(&dir),
        None => show(),
    }
}

fn show() {
    let mut backend = match GtkBackend::new() {
        Ok(backend) => backend,
        Err(err) => {
            error!(%err, "gtk backend failed to start");
            return;
        }
    };

    backend.render(&opening().sample(1.0));
    backend.run();
}

fn compare(dir: &Path) {
    if let Err(err) = gtk::init() {
        error!(%err, "gtk failed to initialise");
        return;
    }

    match wig::compare(&opening().sample(0.5), dir) {
        Ok(report) => info!(
            differing = report.differing,
            total = report.total(),
            "compared"
        ),
        Err(err) => error!(%err, "comparison failed"),
    }
}

fn animate(dir: &Path) {
    let animation = opening();

    if let Err(err) = std::fs::create_dir_all(dir) {
        error!(%err, "frame directory not created");
        return;
    }

    for frame in 0..FRAMES {
        let p = frame as f64 / (FRAMES - 1) as f64;
        SvgBackend::new(dir.join(format!("{frame:02}.svg"))).render(&animation.sample(p));
    }

    info!(frames = FRAMES, dir = %dir.display(), "animated");
}
