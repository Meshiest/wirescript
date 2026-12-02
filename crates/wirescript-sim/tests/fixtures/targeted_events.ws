// Targeted custom events: a send addressed to an entity reaches only the
// isObject receivers in that spawned copy (or the pasted grid), and an
// untargeted send reaches only the receivers without isObject.
var a: entity
var b: entity
var me: entity
var one: int = 1
var two: int = 2
var three: int = 3
let go: exec

on Loaded() {
  a = SpawnPrefab(prefab = $./targeted_child.ws)
  b = SpawnPrefab(prefab = $./targeted_child.ws)
  me = ReadBrickGrid()
  await SleepTicks(_, delay = 1)
  emit go
}

on go {
  a.SendCustomEvent("t.hello", me, one)
  b.SendCustomEvent("t.hello", me, two)
  SendCustomEvent("t.untargeted", three)
}

on CustomEvent("t.reply", isObject = true) -> (msg: string) {
  BroadcastChatMessage("root got: ${msg}")
}

// Without isObject this receiver hears only untargeted sends.
on CustomEvent("t.reply") -> (msg: string) {
  BroadcastChatMessage("unscoped receiver got: ${msg}")
}
