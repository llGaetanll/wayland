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
