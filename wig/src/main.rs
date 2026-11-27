mod args;
mod command;
mod demo;

use std::ffi::OsStr;
use std::path::Path;
use std::path::PathBuf;

use clap::Parser;
use tracing::error;
use tracing::info;
use tracing::warn;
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
        Some(Command::Fmt { path, write }) => format(&path, write),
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

fn format(path: &Path, write: bool) {
    let directory = match path.is_dir() {
        true => path.to_owned(),
        false => path.parent().unwrap_or(Path::new(".")).to_owned(),
    };

    let settings = match wig::Settings::read(&directory) {
        Ok(settings) => settings,
        Err(err) => {
            error!(%err, "the settings do not read");
            return;
        }
    };

    let formatter = wig::Formatter::new(settings);
    let mut changed = 0;

    for path in sources(path) {
        let Ok(source) = std::fs::read_to_string(&path) else {
            error!(path = %path.display(), "no wig source read");
            continue;
        };

        let formatted = match formatter.format(&source) {
            Ok(formatted) => formatted,
            Err(err) => {
                error!(%err, path = %path.display(), "the source is not valid wig");
                continue;
            }
        };

        if formatted == source {
            continue;
        }

        changed += 1;

        if !write {
            warn!(path = %path.display(), "would be formatted");
            continue;
        }

        match std::fs::write(&path, formatted) {
            Ok(()) => info!(path = %path.display(), "formatted"),
            Err(err) => error!(%err, path = %path.display(), "not written"),
        }
    }

    if changed == 0 {
        info!("every file is formatted");
    }
}

fn sources(path: &Path) -> Vec<PathBuf> {
    if path.is_file() {
        return vec![path.to_owned()];
    }

    let Ok(entries) = std::fs::read_dir(path) else {
        return Vec::new();
    };

    let mut paths: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension() == Some(OsStr::new("wig")))
        .collect();
    paths.sort();

    paths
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
