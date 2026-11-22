# The wig language

A language for writing interfaces, in the shape of Haskell: a type signature
with `::`, an equation with the parameters on the left of the `=`, application
by juxtaposition, no semantic whitespace.

Every definition begins with `let`, the only keyword the language needs for
one. It is not decoration. Application by juxtaposition with no layout rule
would otherwise leave the top level ambiguous — after `let main = panel x`, a
following `swatch { id } = ..` could be another argument — and nothing resolves
it until the `=` arrives, which is past what one token of lookahead can see.
With `let` the grammar has no conflicts at all, and a plain recursive descent
parser needs no backtracking.

```wig
let panel :: { id :: Str, width :: Num, height :: Num } -> [Node] -> Node
let panel { id, width, height } cs =
    box { id, width, height, radius = 16, background = theme.paper } cs

let main :: Node
let main =
    panel { id = "card", width = 320, height = 200 } [
        swatch  { id = "swatch",    fill = accent, at = (24, 24) },
        label   { id = "title",  content = "wig",  at = (24, 104) },
        divider { id = "rule",     width = 272,    at = (24, 134) } ]
```

Attributes are a record, not positional arguments, because an element has many
properties and most calls set a few. A field may be punned: `box { id, width }`
is `box { id = id, width = width }`. A parameter may be a record pattern:
`{ id, fill, at }` binds those three fields of the record it is given. The two
together are why a component reads like an element.

A field is read back out with `.`: `theme.paper`, and `theme.ink.paper` for a
record inside a record. It binds tighter than application, so `panel theme.ink`
passes one argument rather than two. A palette is therefore one record a
component can take whole, instead of loose definitions it has to name one by
one. Nothing reads into a tuple: `at` can be passed along but not taken apart,
which is why there is no arithmetic worth having yet.

Children are the second argument, an ordinary list. There is no block syntax
and no indentation rule: the formatting above is a convention a formatter can
keep, not something the grammar knows about.

An element is an ordinary function returning a `Node`, so the element set and
the style set are a library rather than keywords.

Ids are written out. The element tree requires them and the language does not
invent them, because a component used twice would otherwise produce two nodes
claiming the same identity.

Comments are `--` to the end of a line, or `--[[` to `]]--` across as many
lines as you like. Tao's `#` was given up so that `#c84b31` can be a colour: a
UI language writes far more colours than comments.

`let name = value in body` is the same keyword inside an expression, told
apart by the `in`, and costs the grammar nothing.

Present: records, field access, lists, tuples, application, `let .. in`.
Absent: state, effects, pattern matching, conditionals, arithmetic, imports,
lambdas, and any way to pipe.

`tree-sitter-wig/install.sh` builds the parser and points neovim at it without
writing anything into the neovim config.

## What writing components asked for

`components/` is the library, written in wig. It is thin, and each thing it
cannot do is a language feature:

- **Imports.** A file cannot use another file's definitions, which is why a
  directory is concatenated. This is the one that hurts now.
- **Arithmetic.** No `+` or `-`, so nothing can be derived: every size and
  position is a literal, and a component cannot place its own children
  relative to itself. It needs a way into a tuple first, or positions need to
  become records.
- **Layout.** Every child is placed by hand, so components take `x` and `y`
  arguments that a layout would own instead.
