// Container reads outside a handler, driven by world_pure_reads.script. Each
// read runs when the grid loads, on the update after its container changes and
// when its index or key changes, so a handler sees the new value on the next
// update, while its own read of the container sees it at once.
var xs: int[] = [10, 20, 30]
var idx: int = 0
var m: Map<string, int>
let first = xs[0]
let at = xs[idx]
let n = xs.length()
let score = m.get("alice")
on ChatCommand("bump", "") -> (controller, arguments) {
  xs[0] = xs[0] + 1
  BroadcastChatMessage("bumped to ${xs[0]}, pure still ${first}")
}
on ChatCommand("push", "") -> (controller, arguments) { xs.push(5) }
on ChatCommand("idx", "") -> (controller, arguments) { idx = 2 }
on ChatCommand("score", "") -> (controller, arguments) { m.set("alice", 7) }
on ChatCommand("show", "") -> (controller, arguments) {
  BroadcastChatMessage("first ${first} at ${at} n ${n} score ${score}")
}
