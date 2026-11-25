mod args;
mod command;
mod demo;

use std::ffi::OsStr;
use std::path::Path;
use std::path::PathBuf;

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
        Some(Command::Render { path, entry, svg }) => render(&path, &entry, svg.as_deref()),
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

fn render(path: &Path, entry: &str, svg: Option<&Path>) {
    let source = match source(path) {
        Ok(source) => source,
        Err(err) => {
            error!(%err, path = %path.display(), "no wig source read");
            return;
        }
    };

    let program = match wig::Program::parse(&source) {
        Ok(program) => program,
        Err(err) => {
            error!(%err, "the source is not valid wig");
            return;
        }
    };

    let tree = match program.node(entry) {
        Ok(tree) => tree,
        Err(err) => {
            error!(%err, entry, known = ?program.names(), "no tree built");
            return;
        }
    };

    match svg {
        Some(path) => SvgBackend::new(path).render(&tree),
        None => match GtkBackend::new() {
            Ok(mut backend) => {
                backend.render(&tree);
                backend.run();
            }
            Err(err) => error!(%err, "gtk backend failed to start"),
        },
    }
}

fn source(path: &Path) -> std::io::Result<String> {
    if path.is_file() {
        return std::fs::read_to_string(path);
    }

    let mut paths: Vec<PathBuf> = std::fs::read_dir(path)?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension() == Some(OsStr::new("wig")))
        .collect();
    paths.sort();

    let mut source = String::new();

    for path in paths {
        source.push_str(&std::fs::read_to_string(path)?);
        source.push('\n');
    }

    Ok(source)
}
