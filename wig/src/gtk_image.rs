use std::path::Path;

use gtk::gdk_pixbuf::Pixbuf;
use gtk::glib::Error;
use gtk::prelude::ContainerExt;
use gtk::prelude::CssProviderExt;
use gtk::prelude::OffscreenWindowExt;
use gtk::prelude::WidgetExt;

use crate::gtk_backend::build_tree;
use crate::node::Node;

pub fn to_pixbuf(root: &Node) -> Result<Pixbuf, Error> {
    let (widget, css) = build_tree(root);

    let provider = gtk::CssProvider::new();
    provider.load_from_data(css.as_bytes())?;

    let Some(screen) = gtk::gdk::Screen::default() else {
        return Err(Error::new(
            gtk::gdk_pixbuf::PixbufError::Failed,
            "no screen",
        ));
    };

    gtk::StyleContext::add_provider_for_screen(
        &screen,
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );

    let window = gtk::OffscreenWindow::new();
    window.add(&widget);
    window.show_all();

    while gtk::events_pending() {
        gtk::main_iteration();
    }

    window
        .pixbuf()
        .ok_or_else(|| Error::new(gtk::gdk_pixbuf::PixbufError::Failed, "nothing was drawn"))
}

pub fn to_png(root: &Node, path: &Path) -> Result<(), Error> {
    to_pixbuf(root)?.savev(path, "png", &[])
}
