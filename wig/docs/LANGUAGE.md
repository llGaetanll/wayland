# The wig language

`wig render <path> [--entry main] [--svg out.svg]` reads `.wig` source and
builds an element tree from it. A path may be a file or a directory, and a
directory is every `.wig` file in it, concatenated — a stopgap until there are
imports.

The flavour is [Tao](https://github.com/zesterer/tao): `def` and `fn` with type
signatures, `= params => body`, `->` for piping, `[a, b]` lists, no semantic
whitespace, everything an expression.

```wig
def accent : Color = #c84b31

fn swatch : Str -> Color -> Node =
    id, fill => box {
        id = id,
        width = 96,
        background = fill,
        at = (24, 24),
    }

def card : Node = box {
    id = "card",
    background = paper,
    children = [swatch("swatch", accent)],
}
```

A file is a list of definitions. `def` binds a value, `fn` binds a function and
names its parameters after the `=`. Type signatures are optional in the grammar
and expected in practice.

An element is an ordinary function returning a `Node`, called with a record:
`box { .. }` is sugar for `box({ .. })`. So the element set and the style set
are a library, not keywords, and adding one costs the language nothing.

Ids are written out. The element tree requires them and the language does not
invent them, because a component used twice would otherwise produce two nodes
claiming the same identity.

Comments are `--`, not Tao's `#`, which is kept for colour literals. A UI
language writes far more colours than comments.

Present: records, lists, tuples, calls, `let .. in`, the `->` pipe. Absent:
state of any kind, effects, pattern matching, conditionals, imports. The last
three are Tao's and will fit when something needs them.

`tree-sitter-wig/install.sh` builds the parser and points neovim at it without
writing anything into the neovim config.

## What writing components asked for

`components/` is the library, written in wig. It is thin, and each thing it
cannot do is a language feature:

- **Imports.** A file cannot use another file's definitions, which is why a
  directory is concatenated. This is the one that hurts now.
- **Arithmetic.** No `+` or `-`, so nothing can be derived: every size and
  position is a literal, and a component cannot place its own children
  relative to itself.
- **Field access.** A palette has to be loose `def`s rather than one record,
  because there is no `theme.paper`.
- **Layout.** Every child is placed by hand, so components take `x` and `y`
  arguments that a layout would own instead.
