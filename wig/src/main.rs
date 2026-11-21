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
use crate::demo::card;

fn main() {
    tracing_subscriber::fmt().init();

    match Args::parse().command {
        Some(Command::Svg { path }) => SvgBackend::new(path).render(&card()),
        Some(Command::Compare { dir }) => compare(&dir),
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

    backend.render(&card());
    backend.run();
}

fn compare(dir: &Path) {
    if let Err(err) = gtk::init() {
        error!(%err, "gtk failed to initialise");
        return;
    }

    match wig::compare(&card(), dir) {
        Ok(report) => info!(
            differing = report.differing,
            total = report.total(),
            "compared"
        ),
        Err(err) => error!(%err, "comparison failed"),
    }
}
