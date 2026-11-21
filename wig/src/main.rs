mod args;
mod command;
mod demo;

use clap::Parser;
use tracing::error;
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
