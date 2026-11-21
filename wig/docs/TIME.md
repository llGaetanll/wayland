# No time

There is no clock in this library. No animations, no transitions, no durations,
no frame callbacks, no timestamps in the tree.

Time is IO. A tree that reads a clock renders differently on every run: nothing
is reproducible, a test is flaky by construction, and a bug cannot be replayed
from what we recorded. Letting it in early is how it becomes impossible to take
out.

`src/` currently holds the blob spike, which does drive a GTK frame clock
directly. It is an experiment, not the library.
