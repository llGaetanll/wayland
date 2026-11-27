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
    let margin = 24 in
    let width = 320 in
    panel { id = "card", width, height = 200 } [
        swatch { id = "swatch", fill = theme.accent,
                 at = { x = margin, y = margin } },
        label { id = "title", content = "wig",
                at = { x = margin, y = 104 } },
        divider { id = "rule", width = width - margin * 2,
                  at = { x = margin, y = 134 } } ]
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
one. There are no tuples: a position is `{ x = 24, y = 24 }`, so one accessor
reaches everything a program can hold. A tuple would have needed a second kind
of accessor to serve one field, while `at.x` is what arithmetic derives a
position from.

Arithmetic is `+ - * /` on numbers. Multiplication binds tighter than
addition, a level runs left to right, and parentheses override both.
Application binds tighter than every operator, so `half 20 + 4` is
`(half 20) + 4`: an operator takes values, and application is what makes one.
There is one number type and no operator is overloaded — `+` is
`Num -> Num -> Num` and nothing else — which keeps type classes out of the
language.

A `-` where a value is expected negates, as in `{ x = -4 }` or `2 - -3`. In
argument position it cannot: nothing in the grammar depends on whitespace, so
`half 20 -1` is the same tokens as `half 20 - 1` and both are subtraction.
`half (-1)` says the other thing. Haskell reads it the same way, for the same
reason.

Dividing by zero is an error with a line and a column rather than an infinity.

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

Every definition carries a signature, and one without it is an error naming
it. That is not politeness: with a declared type for everything at the top
level, a checker can check a body against a known type instead of inferring
one, which is what keeps records out of row polymorphism and the language out
of type classes. A signature must sit directly above its equation.

A record type is exact. It lists the fields a value of it has, all of them,
and no field may be absent. A field may have a default, written in the type
where the field is declared:

```wig
let panel :: { id :: Str, width :: Num, radius :: Num = 16 } -> [Node] -> Node
```

A call that leaves `radius` out gets 16, and one that gives it wins. The
default is an ordinary expression, so it can name anything the file defines,
and it lives in the type rather than in the parameter pattern because the type
is what a call site is judged against: a pattern saying a field may be missing
while the type says it must be there would be two answers to one question.

Defaults are the reason wig needs no optional fields. The three things that
get confused with each other are a field that may be absent, a value that may
be empty, and a field that has a default when it is left out. Elements want
the third. A `Str` that might be nothing wants the second, which an `Option`
would do if anything needed one yet. The first, nothing needs.

`box` and `text` are the one place the checker has a rule of its own, because
their attribute records vary from call to call and their defaults live in
Rust. The attributes each element takes are declared in
`src/lang/attributes.rs`, and a call's record is checked field by field
against them. Writing those
signatures in wig instead, with defaults, is what would retire the rule and
make an element an ordinary function again.

Every definition is checked before a program runs. The checker is
monomorphic and bidirectional: it checks a body against the type its
signature declares rather than inferring one, and it has no type variables,
because with no lambdas and nothing like `map` there is nothing yet for a
variable to stand for. When those arrive, variables arrive with them.

What that catches, before anything is evaluated: a body that is not what its
signature promises, a field the record it is given does not declare, a
missing field with no default, arithmetic on a colour, a function given too
few arguments, an attribute of the wrong type, a type name nothing defines.
What it cannot: a definition in terms of itself and a division by zero, both
of which wait for evaluation.

An empty list has no type on its own, so `[]` is only legal where something
says what it holds — a parameter's type, or an element's children. There is
no way to annotate an expression.

Everything inside a definition is an expression. There are no statements, no
blocks and no sequencing: a body is one expression, `let .. in` is an
expression, and a record, a list and an application are expressions wherever
they appear. The only thing that is not an expression is a declaration, and
the top level is a list of them — which is Haskell's answer too. Closing that
last gap would mean a file being an expression itself: a record of
definitions, with `let` as the way a field is written. That is the same
change as imports, since a module worth importing is then a record worth
reaching into, and it is the reason to decide the two together rather than
one before the other.

Present: records, field access, lists, arithmetic, application, `let .. in`,
defaults, a type checker. Absent: state, effects, pattern matching,
conditionals, imports, lambdas, tuples, partial application, type variables,
optional fields, `Option`, named types, and any way to pipe.

`tree-sitter-wig/install.sh` builds the parser and points neovim at it without
writing anything into the neovim config.

## What writing components asked for

`components/` is the library, written in wig. It is thin, and each thing it
cannot do is a language feature:

- **Imports.** A file cannot use another file's definitions, which is why a
  directory is concatenated. This is the one that hurts now.
- **Type aliases.** `{ x :: Num, y :: Num }` is written out at every
  signature that takes a position.
- **Layout.** Every child is placed by hand, so components take an `at` that a
  layout would own instead. Arithmetic made the margins derive from one
  another, which is as far as placing things by hand can go.
