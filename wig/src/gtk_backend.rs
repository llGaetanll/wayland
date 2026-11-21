use std::fmt::Write;

use gtk::glib::BoolError;
use gtk::prelude::Cast;
use gtk::prelude::ContainerExt;
use gtk::prelude::CssProviderExt;
use gtk::prelude::FixedExt;
use gtk::prelude::StyleContextExt;
use gtk::prelude::WidgetExt;
use gtk_layer_shell::Edge;
use gtk_layer_shell::Layer;
use gtk_layer_shell::LayerShell;
use tracing::error;

use crate::backend::Backend;
use crate::defaults::FONT_FAMILY;
use crate::defaults::FONT_SIZE;
use crate::defaults::TEXT_COLOR;
use crate::element::Element;
use crate::node::Node;
use crate::style::Style;

const MARGIN: i32 = 16;

pub struct GtkBackend {
    window: gtk::Window,
    provider: gtk::CssProvider,
}

impl GtkBackend {
    pub fn new() -> Result<Self, BoolError> {
        gtk::init()?;

        let window = gtk::Window::new(gtk::WindowType::Toplevel);
        window.init_layer_shell();
        window.set_layer(Layer::Overlay);
        window.set_anchor(Edge::Top, true);
        window.set_anchor(Edge::Right, true);
        window.set_layer_shell_margin(Edge::Top, MARGIN);
        window.set_layer_shell_margin(Edge::Right, MARGIN);

        let provider = gtk::CssProvider::new();

        let Some(screen) = gtk::gdk::Screen::default() else {
            return Err(BoolError::new("no screen", file!(), "new", line!()));
        };

        gtk::StyleContext::add_provider_for_screen(
            &screen,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );

        Ok(Self { window, provider })
    }

    pub fn run(&self) {
        gtk::main();
    }
}

impl Backend for GtkBackend {
    fn render(&mut self, root: &Node) {
        for child in self.window.children() {
            self.window.remove(&child);
        }

        let (widget, css) = build_tree(root);

        if let Err(err) = self.provider.load_from_data(css.as_bytes()) {
            error!(%err, "generated stylesheet rejected");
        }

        self.window.add(&widget);
        self.window.show_all();
    }
}

pub(crate) fn build_tree(root: &Node) -> (gtk::Widget, String) {
    let mut css = format!(
        "window {{ background-color: transparent; }}\n\
         label {{ font-family: {FONT_FAMILY}; font-size: {FONT_SIZE}px; color: rgb({}, {}, {}); }}\n",
        TEXT_COLOR.r, TEXT_COLOR.g, TEXT_COLOR.b
    );
    let mut next = 0;
    let widget = build(root, &mut css, &mut next);

    (widget, css)
}

fn build(node: &Node, css: &mut String, next: &mut usize) -> gtk::Widget {
    let class = format!("wig-{next}");
    *next += 1;
    push_rules(&class, &node.style, css);

    let widget: gtk::Widget = match &node.element {
        Element::Box => {
            let fixed = gtk::Fixed::new();

            for child in &node.children {
                let built = build(child, css, next);
                fixed.put(
                    &built,
                    child.style.position.x as i32,
                    child.style.position.y as i32,
                );
            }

            let painted = gtk::Box::new(gtk::Orientation::Vertical, 0);
            painted.add(&fixed);

            painted.upcast()
        }
        Element::Text(text) => gtk::Label::new(Some(text)).upcast(),
    };

    widget.set_widget_name(&node.id);
    widget.style_context().add_class(&class);
    widget.set_size_request(
        node.style.width.map_or(-1, |w| w as i32),
        node.style.height.map_or(-1, |h| h as i32),
    );

    widget
}

fn push_rules(class: &str, style: &Style, css: &mut String) {
    let _ = write!(css, ".{class} {{");

    if let Some(c) = style.background {
        let _ = write!(
            css,
            " background-color: rgba({}, {}, {}, {});",
            c.r, c.g, c.b, c.a
        );
    }

    if style.border_radius > 0.0 {
        let _ = write!(css, " border-radius: {}px;", style.border_radius);
    }

    if style.opacity < 1.0 {
        let _ = write!(css, " opacity: {};", style.opacity);
    }

    let _ = writeln!(css, " }}");
}
