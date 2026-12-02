// Spawned by targeted_events.ws. Hears only sends targeted at its own copy,
// and answers the build that asked.
var replyTo: entity
var tag: string = ""
on CustomEvent("t.hello", isObject = true) -> (back: entity, n: int) {
  replyTo = back
  tag = "copy got ${n}"
  back.SendCustomEvent("t.reply", tag)
}
on CustomEvent("t.untargeted") -> (n: int) {
  BroadcastChatMessage("copy heard untargeted ${n}")
}
