# The formatter

Nothing in the grammar depends on whitespace, so every arrangement of a wig
program means the same thing and exactly one of them should be written down.
`wig fmt <path>` says which files would change; `wig fmt <path> --write`
changes them. Every `.wig` file in this repo is formatted, and a test says so.

## Where it is built

On `src/lang/`, ours, not on tree-sitter. The grammar is there to make an
editor highlight wig; the toolchain should not depend on it to do a job this
central, and a second parser is a second answer to what a program means.

So the formatter is the same lexer and the same parser the compiler uses. It
lays out the tree they produce, which means it cannot drift from the language:
a construct the parser does not accept never reaches it, and a construct it
cannot print does not compile either.

Two things are not in that tree, and the formatter puts them back.

**Comments**, which the lexer keeps as tokens and the parser drops. The
formatter takes them from the token stream and places them by their ranges: a
comment on its own line leads the next declaration, a comment after code
trails that line, and a blank line between a comment and what follows it is
kept.

**Parentheses**, which the parser discards — `(2 + 3) * 4` and `2 + 3 * 4` are
different trees, not different spellings, and only one of them needs the
parentheses. So the printer puts them back from precedence: an operand looser
than its operator, an argument that is not an atom, the right side of a
left-associative operator at its own level. The parentheses that changed
nothing do not come back, which is the formatter choosing the one spelling,
as it does for a punned field: `{ id = id }` is written `{ id }`, because
that is what punning is for.

## What it decides

Settings live in `wig.toml`, found by walking up from the file being
formatted. The defaults are the repo's own:

```toml
indent = 4
tabs = false
width = 79
```

**A signature is one line**, however long it gets. Three of the library's
signatures are wider than the width because of it. A type broken across lines
reads worse than a long one, and the real answer to a long signature is a type
alias, which the language does not have yet.

**A record is one line, or one field per line.** Nothing in between. The
fields indent one level from the line that opened the record, and the closing
brace sits under that line's start.

**An argument that has to break breaks where it stands.** `panel { .. } [ .. ]`
keeps the function and the opening of each argument on the line they are on,
so a call that grows a long record does not move its own name. What decides
is the column the argument starts at, not the depth it is nested at — the
same call formats differently inside a list than at the top of a body, which
is the point.

**Nothing is aligned.** `=` signs are not lined up across neighbouring
fields. Alignment looks tidy in a finished file and is unstable in a living
one: a field with a longer name reflows the whole block, so a one-token edit
shows up as a ten-line diff. This is the thing that just bit the demo.

**No trailing commas.** The grammar allows one so that a hand-written list
can be reordered without touching its last line, but the formatter normalises
it away, because it is choosing the one spelling.

**A signature stays with its equation.** No blank line between `let swatch ::`
and `let swatch { .. } =`, ever, and at most one blank line between
definitions. When a signature does not fit, the type moves to its own line
indented one level, which is what `components/ui.wig` does now.

**Binary operators get spaces, prefix minus does not.** `width - margin * 2`,
and `{ x = -4 }`. This is where the formatter earns its keep: `half 20 -1`
parses as `half 20 - 1`, so that is how the formatter writes it. The one
spelling in the language that can mislead a reader is one the formatter
deletes.

**Field order is preserved.** Records are not sorted. Order is visible in
error messages and in the diff, and sorting would move lines the author did
not touch for no gain.

## What it must not break

The formatter has no opinions about meaning. Three properties are tested:

- Formatting is idempotent: formatting a formatted file changes nothing.
- Formatting does not change the tree a program builds. The demo and the card
  render byte for byte as they did before their files were reformatted.
- Every `.wig` file in the repo is already formatted, which keeps the files
  and the formatter honest — the same trick as the `include_str!` tests that
  keep the sources and the parser honest.

## What it does not do yet

A long arithmetic expression stays on one line: there is no rule for breaking
around an operator, because nothing in the repo has needed one. A `let .. in`
chain puts each binding on its own line and the body under them, which is
what the demo wanted and all it has been asked for.

Every construct the language grows from here needs a line in this file and a
branch in the printer, which is the whole reason it exists this early.
