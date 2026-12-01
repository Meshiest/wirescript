// `any` vars, driven by world_any_var.script: each is a one-element array
// holding a value of any kind, so one var holds a number and then a string.
// `shown` reads them outside a handler, so it follows them an update later.
var held: any
var last: any = "none"
let shown = "${held} / ${last}"
on ChatCommand("num", "") -> (controller, arguments) {
  held = 42
  last = held
}
on ChatCommand("text", "") -> (controller, arguments) {
  held = "hi"
  static var count: any = 0
  count = 7
  BroadcastChatMessage("in handler ${held}, count ${count}")
}
on ChatCommand("show", "") -> (controller, arguments) { BroadcastChatMessage(shown) }
