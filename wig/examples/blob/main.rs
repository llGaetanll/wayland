mod blob;
mod harmonic;

use std::cell::Cell;
use std::rc::Rc;

use gtk::glib::ControlFlow;
use gtk::glib::Propagation;
use gtk::prelude::ContainerExt;
use gtk::prelude::CssProviderExt;
use gtk::prelude::WidgetExt;
use gtk::prelude::WidgetExtManual;
use gtk_layer_shell::Edge;
use gtk_layer_shell::Layer;
use gtk_layer_shell::LayerShell;
use tracing::error;

use crate::blob::Blob;

const SIZE: i32 = 320;
const MARGIN: i32 = 16;

fn main() {
    tracing_subscriber::fmt().init();

    if let Err(err) = gtk::init() {
        error!(%err, "gtk failed to initialise");
        return;
    }

    load_css();

    let window = gtk::Window::new(gtk::WindowType::Toplevel);
    window.init_layer_shell();
    window.set_layer(Layer::Overlay);
    window.set_anchor(Edge::Top, true);
    window.set_anchor(Edge::Right, true);
    window.set_layer_shell_margin(Edge::Top, MARGIN);
    window.set_layer_shell_margin(Edge::Right, MARGIN);

    let area = gtk::DrawingArea::new();
    area.set_size_request(SIZE, SIZE);

    let blob = Blob::new();
    let elapsed = Rc::new(Cell::new(0.0));
    let drawn = Rc::clone(&elapsed);

    area.connect_draw(move |area, cr| {
        let width = area.allocated_width() as f64;
        let height = area.allocated_height() as f64;

        if let Err(err) = blob.draw(cr, width, height, drawn.get()) {
            error!(%err, "blob draw failed");
        }

        Propagation::Proceed
    });

    let start = Cell::new(None);

    area.add_tick_callback(move |area, clock| {
        let now = clock.frame_time();
        let begin = *start.get().get_or_insert(now);
        start.set(Some(begin));
        elapsed.set((now - begin) as f64 / 1_000_000.0);
        area.queue_draw();

        ControlFlow::Continue
    });

    window.add(&area);
    window.show_all();
    gtk::main();
}

fn load_css() {
    let provider = gtk::CssProvider::new();
    if let Err(err) = provider.load_from_data(include_bytes!("style.css")) {
        error!(%err, "stylesheet rejected");
        return;
    }

    let Some(screen) = gtk::gdk::Screen::default() else {
        error!("no screen to attach the stylesheet to");
        return;
    };

    gtk::StyleContext::add_provider_for_screen(
        &screen,
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
}
