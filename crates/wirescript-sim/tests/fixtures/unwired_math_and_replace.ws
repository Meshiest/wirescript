// An unwired operand of an extended-math gate reads 0 (the folded 0 in
// `max(t, 0)`), and Replace with its limits at their defaults replaces every
// match.
var t: float = -2.5
var u: float = 3.25
var n: int = -4
var name: string = "a<b<c"
on Loaded() {
  var cs: int = max(round(t * 100.0), 0)
  var up: int = max(round(u * 100.0), 0)
  BroadcastChatMessage("max ${cs} ${up} ${max(n, 0)} ${min(u, 0.0)}")
  BroadcastChatMessage("replace ${name.Replace("<", "&lt;")} ${name.Replace("x", "y")}")
}
