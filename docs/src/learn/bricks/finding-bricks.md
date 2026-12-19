# Finding Bricks

<!-- learn-links -->
<div class="learn-links">

**Before this:** [Placing Bricks](placing-bricks.md), [Looping Over a List](../loops/looping-over-a-list.md)

**Next steps:** [Moving Bricks](moving-bricks.md)

</div>
<!-- /learn-links -->

[Placing Bricks](placing-bricks.md) started from one brick the chip was given.
A chip can also look for bricks itself. This one clears a pad: a button
deletes every brick standing on it and reports how many there were.

<!-- toc -->
## Contents

- [Code](#code)
- [Run](#run)
- [Under the Hood](#under-the-hood)
- [Modify](#modify)
- [Make](#make)
- [Good to Know](#good-to-know)
<!-- /toc -->

```wiring
brick Brick -> chip pad
button Held -> chip clear
chip sign -> decal Text
```

## Code

```wirescript name=bk2-clear
@left in pad: brick
@left in clear: exec
var found: brick[]
var note: string = "Ready"
@right out sign = note.Value

on clear {
  let center = pad.GetBrickLocalPosition()
  let top = center.z + pad.GetBrickSize().Extent.z / 2.0
  let n = found.fillFromBoxBricks(
    Vec(center.x - 50.0, center.y - 50.0, top + 1.0),
    Vec(center.x + 50.0, center.y + 50.0, top + 100.0),
    grid = pad.GetBrickGrid().Grid
  )
  for b in found {
    b.DeleteBrick()
  }
  note = "Cleared ${n}"
}
```

- `found` is a list of bricks.
- `fillFromBoxBricks(min, max)` fills it with every brick in a box, given by
  two opposite corners, and gives how many it found.
- The box starts just above the pad's top face and reaches 100 units up:
  10 studs either way from the pad's center, 10 studs high.
- `for b in found` deletes each one.

Stack a few bricks on the pad and press the button. What does the sign say?
Why does the box start one unit above the pad, and not at its top face?

## Run

Compile the chip and paste it in-game, away from the pad. Place a large flat
brick as the pad, add **Read Brick** to it, and wire its **Brick** to `pad`.
Wire a **Button**'s **Held** to `clear`, and `sign` to a **Text Decal**'s
**Text**.

Build on the pad and press the button: the bricks on it disappear, and the
sign says how many. The pad stays.

## Under the Hood

A box finds every brick that overlaps it, so a box reaching into the pad
would find the pad too, and the chip would delete it. The pad's top face is
at `top`, and starting the box one unit higher keeps the pad out. `Extent.z`
is the pad's height (its size after its orientation), so `top` is its center
plus half that.

`fillFromBoxBricks` replaces what the list held before, so each press starts
from an empty list. The number it gives is the list's length. The game caps
how many bricks one search returns, and `n.Truncated` is `true` when the cap
cut the list short.

The search sees other players' bricks only if the chip's owner may detect
them, and `DeleteBrick` removes a brick only if the owner may build on it.
Like [PlaceBrick](placing-bricks.md#under-the-hood), it continues on
**Failed** when the game refuses.

## Modify

1. Make the box taller, and test it with a tower from
   [Placing Bricks](placing-bricks.md).
2. Count without deleting: take out the loop, so the button only reports.
3. Recolor instead of delete: `b.SetBrickProperty(Color, Color(1.0, 0.0,
   0.0))`.

## Make

A "keep off the grass" pad: every second, if anything stands on it, clear it
and show "Keep off!" on a sign for a moment.

```wiring
brick Brick -> chip lawn
chip sign -> decal Text
```

## Good to Know

- `GetBrickAtLocalPosition(position)` finds the one brick at a position, for
  when you know the spot.
- `components.fillFromBrickComponents(brick)` lists a brick's components, and
  `component.GetComponentBrick()` goes the other way.
- Searches use the world's grid unless `grid` names another.

See [Finding bricks](../../builtins.md#finding-bricks) in the reference.

Next: [Moving Bricks](moving-bricks.md).
