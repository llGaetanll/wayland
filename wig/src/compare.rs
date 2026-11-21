use std::fs;
use std::path::Path;

use gtk::gdk_pixbuf::Colorspace;
use gtk::gdk_pixbuf::Pixbuf;
use gtk::gdk_pixbuf::PixbufError;
use gtk::glib::Bytes;
use gtk::glib::Error;

use crate::comparison::Comparison;
use crate::gtk_image::to_pixbuf;
use crate::node::Node;
use crate::svg::to_svg;

const TOLERANCE: u8 = 16;

pub fn compare(root: &Node, dir: &Path) -> Result<Comparison, Error> {
    fs::create_dir_all(dir)
        .map_err(|err| Error::new(PixbufError::Failed, &format!("{dir:?}: {err}")))?;

    let svg_path = dir.join("svg.svg");
    fs::write(&svg_path, to_svg(root))
        .map_err(|err| Error::new(PixbufError::Failed, &format!("{svg_path:?}: {err}")))?;

    let gtk = to_pixbuf(root)?;
    let svg = Pixbuf::from_file(&svg_path)?;

    gtk.savev(dir.join("gtk.png"), "png", &[])?;
    svg.savev(dir.join("svg.png"), "png", &[])?;

    if gtk.width() != svg.width() || gtk.height() != svg.height() {
        return Err(Error::new(
            PixbufError::Failed,
            &format!(
                "sizes differ: gtk {}x{}, svg {}x{}",
                gtk.width(),
                gtk.height(),
                svg.width(),
                svg.height()
            ),
        ));
    }

    let (differing, diff) = diff(&gtk, &svg);
    diff.savev(dir.join("diff.png"), "png", &[])?;

    Ok(Comparison {
        width: gtk.width(),
        height: gtk.height(),
        differing,
    })
}

fn diff(gtk: &Pixbuf, svg: &Pixbuf) -> (usize, Pixbuf) {
    let width = gtk.width();
    let height = gtk.height();
    let left = gtk.read_pixel_bytes();
    let right = svg.read_pixel_bytes();
    let mut out = Vec::with_capacity((width * height * 4) as usize);
    let mut differing = 0;

    for y in 0..height {
        for x in 0..width {
            let a = pixel(&left, gtk.rowstride(), gtk.n_channels(), x, y);
            let b = pixel(&right, svg.rowstride(), svg.n_channels(), x, y);

            if a.iter()
                .zip(b.iter())
                .any(|(l, r)| l.abs_diff(*r) > TOLERANCE)
            {
                differing += 1;
                out.extend_from_slice(&[255, 0, 255, 255]);
            } else {
                let grey = 255 - (a[0] / 4 + a[1] / 4 + a[2] / 4);
                out.extend_from_slice(&[grey, grey, grey, 40]);
            }
        }
    }

    let pixbuf = Pixbuf::from_bytes(
        &Bytes::from_owned(out),
        Colorspace::Rgb,
        true,
        8,
        width,
        height,
        width * 4,
    );

    (differing, pixbuf)
}

fn pixel(bytes: &[u8], rowstride: i32, channels: i32, x: i32, y: i32) -> [u8; 4] {
    let at = (y * rowstride + x * channels) as usize;

    [
        bytes[at],
        bytes[at + 1],
        bytes[at + 2],
        if channels == 4 { bytes[at + 3] } else { 255 },
    ]
}
