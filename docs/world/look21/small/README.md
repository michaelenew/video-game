# Small things seen from the first ledge (2026-12-24)

## The opening cover waits for the characters

The cover (`game::opening`) lifts only when the view is built, the model of every fighter present and of the lying hunter is in,
and the pipelines are idle, or after 20 s (`view::opening`, tested there). `opening_first_picture.jpg` is `SHOT_OPEN`.

Still wrong: a desktop picture only shows the desktop's order of loading; that a browser's network-loaded models are behind the
cover is shown by the rule's test, not by a film of a browser. On a connection slower than the 20 s the hunter's lantern can
still be seen alone. The pale columns at the right of this picture are not this job's.
