// A receiver two sends reach on one tick runs both deliveries past an `if`
// whose paths rejoin (race refs probe, 5/5 in game): each delivery starts
// with its Exec Unions unpassed.
var a: int = 1
var b: int = 2
var hits: int = 0
var after: int = 0
var odd: int = 0
on Loaded() {
  await SleepTicks(_, delay = 2)
  SendCustomEvent("twice", a)
}
on Loaded() {
  await SleepTicks(_, delay = 2)
  SendCustomEvent("twice", b)
}
on CustomEvent("twice") -> (n: int) {
  hits += 1
  if n == 99 { odd += 1 }
  after += 1
}
on Loaded() {
  await SleepTicks(_, delay = 6)
  BroadcastChatMessage("hits ${hits} after ${after}")
}
