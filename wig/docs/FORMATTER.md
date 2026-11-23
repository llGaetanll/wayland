# Notes towards a formatter

Nothing in the grammar depends on whitespace, so every arrangement of a wig
program means the same thing and exactly one of them should be written down.
Until something does that, the convention is a chore: `components/demo.wig`
had its fields aligned into columns by hand, and dropping tuples moved every
one of them, which is work no one chose.

These are notes, not a specification. They record the decisions a formatter
has to make and which way to jump, so the language does not grow a dozen more
of them first.

## Where it should be built

On `src/lang/`, ours, not on tree-sitter. The grammar is there to make an
editor highlight wig; the toolchain should not depend on it to do a job this
central, and a second parser is a second answer to what a program means.

That makes the lexer throwing comments away a mistake rather than a
constraint. It is the only reason the formatter looked like someone else's
job, and the fix belongs in the lexer: a comment is a token like any other,
kept in the stream with its span, and the parser skips the ones it does not
want. Everything that reads wig then reads the same wig.

Two things have to grow for that to be enough:

- **Comments attach to something.** A comment above a definition belongs to
  that definition; one at the end of a line belongs to that line. Keeping
  them in the token stream is what makes either possible; deciding which is
  the formatter's problem, and the simple rule — a comment on its own line
  leads the next declaration, a comment after code trails that line — covers
  every comment in the repo today.
- **A span is a range.** `Span` is one line and one column, the place an error
  points at. A formatter needs to know where a construct ends as well as
  where it starts, so spans want an end, which errors can use too: a message
  can underline a whole record rather than its opening brace.

## What it decides

**Width is eighty columns**, as the rest of the repo is.

**A construct fits on one line or it breaks completely.** A record that does
not fit puts one field per line, indented one level from the line that opened
it — not two fields on some lines and three on others, which is what the
current files do by hand and what a formatter cannot do predictably.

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

The formatter has no opinions about meaning. Two properties are worth
asserting in tests:

- Formatting is idempotent: formatting a formatted file changes nothing.
- Formatting does not change what a program renders. The repo already checks
  trees against SVG byte for byte, and that check is the right one here:
  format `components/`, render it, compare.

Formatting every `.wig` file in the repo should be a no-op once it exists, and
a test that asserts so is what keeps the files and the formatter honest — the
same trick as the `include_str!` tests that keep the sources and the parser
honest.

A third property is free once comments are tokens: formatting loses nothing.
Strip the formatting from a file and from its formatted self, and the two
token streams, comments included, are identical.

## What it waits for

Nothing here needs imports, types or layout. It does need the language to
stop changing shape every week, which is the argument for writing it soon
rather than late: every construct added before the formatter exists is a
construct whose formatting is decided by hand in six files.
