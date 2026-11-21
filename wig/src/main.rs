mod demo;

use tracing::error;
use wig::Backend;
use wig::GtkBackend;

use crate::demo::card;

fn main() {
    tracing_subscriber::fmt().init();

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
