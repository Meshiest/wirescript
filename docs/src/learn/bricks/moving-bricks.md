# Moving Bricks

<!-- learn-links -->
<div class="learn-links">

**Before this:** [Finding Bricks](finding-bricks.md)

</div>
<!-- /learn-links -->

A brick the chip can reach, it can also move and resize. This lesson makes a
sliding door from one brick: a switch slides it aside, and back.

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
brick Brick -> chip door
switch Enabled -> chip open
```

## Code

```wirescript name=bk3-door
@left in door: brick
@left in open: bool

on open {
  let width = door.GetBrickSize().Extent.y
  door.SetBrickLocalPosition(door.GetBrickLocalPosition() + Vec(0.0, width, 0.0))
}

on !open {
  let width = door.GetBrickSize().Extent.y
  door.SetBrickLocalPosition(door.GetBrickLocalPosition() - Vec(0.0, width, 0.0))
}
```

- `on open` runs when the switch turns on, and `on !open` when it turns off.
- `SetBrickLocalPosition(position)` moves the brick so its center is at
  `position`.
- Each move is the door's own width along `y`, so it slides exactly clear of
  the doorway, and back.

Turn the switch on and off a few times. Then put a brick where the door
slides to and turn the switch on. What happens, and where is the door when
you turn the switch off?

## Run

Compile the chip and paste it in-game. Build a doorway in a wall that runs
along the world's `y` axis, fill it with one brick, add **Read Brick** to that
brick, and wire its **Brick** to `door`. Wire a **Switch**'s **Enabled** to `open`.

Switch on: the door jumps aside by its width. Switch off: it jumps back.

## Under the Hood

A move happens only when the brick fits in its new place and the chip's owner
may build there, as with [PlaceBrick](placing-bricks.md#under-the-hood). When
the game refuses, the call continues on its **Failed** exec, and the door
stays put.

Each handler moves the door from where it is now, not to a fixed place. So a
refused opening followed by a closing moves the door the wrong way: it ends
up one width past where it started. Remembering the door's closed position
avoids that:

```wirescript name=bk3-door-home
@left in door: brick
@left in open: bool
var home: vector

on open {
  home = door.GetBrickLocalPosition()
  let width = door.GetBrickSize().Extent.y
  door.SetBrickLocalPosition(home + Vec(0.0, width, 0.0))
}

on !open {
  door.SetBrickLocalPosition(home)
}
```

`SetBrickSize(size, position)` changes a brick's size, and puts the resized
brick's center at `position`. Grow a bridge one stud at a time, keeping its
near end where it is:

```wirescript name=bk3-bridge
const STEP = 10.0 // one stud

@left in bridge: brick
@left in grow: exec

on grow {
  let size = bridge.GetBrickSize().Size
  bridge.SetBrickSize(
    size + Vec(0.0, STEP, 0.0),
    bridge.GetBrickLocalPosition() + Vec(0.0, STEP / 2.0, 0.0)
  )
}
```

The bridge gets one stud longer, so its center moves half a stud to keep the
near end still.

## Modify

1. Slide the door up instead of aside: move along `z` by its height.
2. Add a `shrink` input to the bridge that does the opposite. What should
   happen when the bridge is one stud long?
3. Turn the door with `SetBrickOrientation` instead of sliding it.

## Make

A drawbridge made of bricks: a button that grows a bridge across a gap one
stud a second until it reaches the far side, then stops. A second button
retracts it.

```wiring
brick Brick -> chip bridge
button1 Held -> chip extend
button2 Held -> chip retract
```

## Good to Know

- Moves are jumps, not slides. For motion you see, move a little at a time
  ([Over Time](../motion/over-time.md)), or use a slider.
- `SetBrickLocalPositionOrientation` moves and turns in one step.
- `SetBrickSize` resizes procedural bricks, such as the ones the default
  brick tool makes.

See [Moving and resizing a
brick](../../builtins.md#moving-and-resizing-a-brick) in the reference.
