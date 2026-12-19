# Prefabs in the Inventory

<!-- learn-links -->
<div class="learn-links">

**Before this:** [Saved Builds](saved-builds.md)

</div>
<!-- /learn-links -->

[Saved Builds](saved-builds.md) spawned a crate wherever the spawner was. A
chip can also hand the crate to a player, as an inventory entry they place
themselves, like a brick.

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
zone "Zone Ref" -> chip pad
```

## Code

The crate file from [Saved Builds](saved-builds.md), `crate.brz`, sits next to
this chip:

```wirescript nocompile
@left in pad: zone

on ZoneEntered(zone = pad) -> (character) {
  character.AddInventoryEntry(prefab = $./crate.brz, count = 3)
}
```

- `AddInventoryEntry(...)` adds one entry to the character's inventory.
- `prefab = $./crate.brz` makes it a prefab entry, holding the crate.
- `count = 3` is how many the entry holds.

Step on the pad. What is new in your inventory, and what can you do with it?

## Run

The block needs `crate.brz` beside it, so its Compile button is off. Save
your crate as in [Saved Builds](saved-builds.md), keep `crate.brz` next to
the chip's `.ws` file, and compile the chip (in the playground, upload
`crate.brz` in the **Prefabs** panel first). Paste it in-game, and wire an
Attached Zone's **Zone Ref** to `pad`.

Each time you step on the pad, the chip adds a crate entry to your
inventory.

A prefab written in place works too, so this version needs no file:

```wirescript name=p8-kit
@left in pad: zone

on ZoneEntered(zone = pad) -> (character) {
  character.AddInventoryEntry(
    prefab = $```
      @label("Box")
      var age: int = 0

      on Clock(interval = 1.0) {
        age += 1
      }
    ```,
    count = 3
  )
}
```

## Under the Hood

The compiled chip holds one **Add Inventory Entry** gate. The entry
is a setting of the gate, not an input: which prefab, and how many. So every
argument to `AddInventoryEntry` is a constant, fixed when you compile.

The prefab is packed into the chip's save, as `SpawnPrefab` packs one. The
reference can be any prefab reference: a `.brz` file, a `.ws` file
([Prefab Files](prefab-files.md)), or a block in place.

The same call can hand out an item, a brick or an entity instead, with
`item = ...`, `brick = ...` or `entityType = ...` in place of `prefab`.
Exactly one of the four is allowed. Two, or none, is `WS028`:

```wirescript name=p8-two expect=WS028
@left in pad: zone

on ZoneEntered(zone = pad) -> (character) {
  character.AddInventoryEntry(item = $Item/bow, prefab = $```
    @label("Box")
  ```)
}
```

`AddInventoryEntry` is the only call that gives a player a prefab. For an
item that comes from a wire, not a constant, use `AddInventoryItem` and the
calls beside it.

## Modify

1. Give a bow instead: `item = $Item/bow, count = 1`.
2. Hand out two entries at once, the crate and a bow, with two calls.
3. Give each player the crate only once: keep the players who already have
   one in a list ([Per-Player State](../references/per-player-state.md)).

## Make

A builder's kit: a pad that hands out three prefabs, a wall piece, a floor
piece and a door, each in its own `.ws` or `.brz` file.

```wiring
zone "Zone Ref" -> chip pad
```

## Good to Know

- `brick = ...` takes a procedural brick's `size` too.
- Left out, `count` is 0.

See [Inventory](../../builtins.md#inventory) in the reference.
