# Animation

A keyframe is an element tree. An animation is a list of them, and `sample(p)`
with `p` in [0, 1] returns the tree between them. Two keyframes interpolate
across the whole range; more are spaced evenly.

Time does not enter. A sampled tree is an ordinary element tree, so both
backends render one with no animation code in either, and whatever converts a
clock into a `p` lives at the edge.

That is what makes the SVG backend pay for itself. `wig animate <dir>` writes a
frame per sample, so a transition can be looked at a frame at a time without
anything running.

Easing is a function on `p`, applied before sampling. The library interpolates
linearly and knows nothing about curves.

There is one `p` for the whole animation, so no property finishes before
another and children cannot be staggered. Per-property timing is the obvious
way out and is deliberately not here.

Identity is the node id, and ids are required rather than inferred from
position in the tree. Keyframes must agree: same ids, same elements, same
number of children, and a property set in one keyframe set in all of them.
`Animation::new` checks this once and returns a `Mismatch` naming the path, so
sampling cannot fail.

Interruption, when it arrives: sample the running animation where it is and use
that tree as the first keyframe of the next one. Position carries over; this
model has nowhere to carry velocity, so it is tweens rather than springs.

Not built: enter and exit, which need keyframes to be allowed to disagree about
which ids exist.
