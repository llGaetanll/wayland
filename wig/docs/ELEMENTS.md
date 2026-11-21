# Element tree

An interface is a tree of nodes, written in Rust. There is no separate
language: the Rust *is* the element tree, and a DSL later would only have to
produce the same tree.

A node is an id, an element, a style, and children. The id is required: it is
how a node is recognised as the same node in another tree, which is what
animation is built on.

## Elements

- **Box** — holds children.
- **Text** — holds a string.

## Styles

The whole set:

- `width`
- `height`
- `border_radius`
- `background`
- `opacity`
- `position`

`position` is absolute positioning.

## Not in

Padding, margin, flex, grid, gap, borders, transforms, shadows,
overflow, z-index, text styling beyond the string itself. Not yet, guided by the
user.

## Defaults

Text has no style properties, so the library fixes its font, size, and colour
in one place and every backend uses those values rather than its target's
defaults. Without that the same tree renders differently on each.
