# Placing Bricks

<!-- learn-links -->
<div class="learn-links">

**Before this:** [Reacting to the Game](../reacting-to-the-game.md), [Vectors and Colors](../values/vectors-and-colors.md)

**Next steps:** [Finding Bricks](finding-bricks.md)

</div>
<!-- /learn-links -->

A chip can build. This one stacks a tower: each press of a button places a
copy of a sample brick on top of the last one.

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
brick Brick -> chip sample
button Held -> chip build
chip sign -> decal Text
```

## Code

```wirescript name=bk1-tower
@left in sample: brick
@left in build: exec
var placed: int = 0
var note: string = "Press to build"
@right out sign = note.Value

on build {
  let size = sample.GetBrickSize().Size
  let rise = size.z * (placed + 1) as float
  let r = PlaceBrick(
    sample.GetBrickAsset(),
    sample.GetBrickLocalPosition() + Vec(0.0, 0.0, rise),
    size = size,
    color = sample.GetBrickProperty(Color),
    grid = sample.GetBrickGrid().Grid
  )
  on r.Failed {
    note = "Something is in the way"
  }
  placed += 1
  note = "${placed} high"
}
```

- `sample` is a `brick`: a reference to one brick in the world. A
  **Read Brick** component on that brick sends it.
- `GetBrickSize()`, `GetBrickAsset()`, `GetBrickLocalPosition()` and
  `GetBrickGrid()` read the sample: how big it is, what kind of brick it is,
  where it is, and what it is built on.
- `PlaceBrick(...)` places a new brick of that kind, `rise` units above the
  sample, the same size and color.
- `on r.Failed { ... }` runs when the game refuses to place it.

Press the button three times. Where does each new brick go, and what does the
sign say? Then put a brick of your own just above the tower and press again.

## Run

Compile the chip and paste it in-game. Place any brick as the sample, open
its components, add **Read Brick**, and wire its **Brick** to `sample`. Wire a
**Button**'s **Held** to `build`, and `sign` to a **Text Decal**'s **Text**.

Each press puts one brick on top of the tower, and the sign counts it: `1
high`, `2 high`, `3 high`. With your own brick in the way, the press does
nothing but change the sign to "Something is in the way". Take your brick
away and press again, and the tower grows where it left off.

## Under the Hood

Positions and sizes are in grid units, 10 to a stud. A brick's position is
its center, and `GetBrickSize().Size` is its full size: a 1x1 brick is
`10, 10, 12`. So a brick `size.z` units above another sits exactly on top of
it, and the `n`th brick of the tower goes `n` times that.

`PlaceBrick` takes the size in the same units, so a copy of the sample is
always the sample's size. The new brick belongs to the chip's owner, and the
game places it only if it fits and they may build there.

When the game refuses, the gate continues on its **Failed** exec instead of
on to the next statement. That is why a refused press leaves `placed` alone:
`placed += 1` and the `"${placed} high"` note come after the call, on the
path that runs only when the brick went in. The handler inside `on r.Failed`
is the other path.

`GetBrickGrid().Grid` is what the sample is built on: the world, or a vehicle
or spawned prefab. Passing it as `grid` builds on the same thing, so the
tower works on a moving build too. Left out, `grid` is the world.

## Modify

1. Build sideways: put the rise in `x` instead of `z`.
2. Give each layer a different color, with `Color(...)` and the `placed`
   count.
3. Add an `@left in reset: exec` that sets `placed` back to 0. What happens
   at the next press, and why?

## Make

A staircase: each press places a step one stud forward and one brick higher
than the last, starting from the sample.

```wiring
brick Brick -> chip first
button Held -> chip step
```

## Good to Know

- `PlaceBrick` cannot place gates or microchips.
- `material` sets the new brick's material, as an int:
  `material = BrickMaterial.Glow.ToInt()`.
- `orientation` turns the new brick. `sample.GetBrickOrientation()` copies
  the sample's.

See [PlaceBrick](../../builtins.md#placebrick) and [Reading a
brick](../../builtins.md#reading-a-brick) in the reference.

Next: [Finding Bricks](finding-bricks.md).
