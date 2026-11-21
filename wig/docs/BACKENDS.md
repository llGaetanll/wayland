# Backends

The element tree is not GTK. A backend translates it into whatever its target
understands, and nothing in the tree may name a GTK type.

GTK is the first target, there will be another target to serve as a harness for
debugging. It should render identically to GTK, however it is out of scope for
now.

- Box → `GtkBox` / `GtkFixed`
- Text → `GtkLabel`
- styles → GTK CSS

Two backends keep the tree from quietly becoming a GTK wrapper.

One trap found already: `GtkFixed` does not paint a CSS background, so a Box
emits a styled `GtkBox` wrapping a `GtkFixed` that holds the children.

Text sits within a pixel between the two: GTK hints glyphs and librsvg does
not. Position, size, and colour match exactly.

`wig compare <dir>` renders a tree through both backends and writes `gtk.png`,
`svg.png`, `svg.svg`, and a `diff.png` marking every pixel that differs. GTK is
drawn into a `GtkOffscreenWindow`, so the check needs no compositor, no
screenshot, and no window to be found on screen.
