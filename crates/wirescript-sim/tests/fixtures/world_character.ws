// Damage, ammo, inventory, aim, hints and temporary permissions, driven by
// world_character.script.
on ChatCommand("hurt", "Damages you") -> (controller, arguments) {
  let c = controller.CharacterOf()
  c.SetDamage(30.0)
  c.IncDamage(15.5)
  let d = c.GetDamage()
  BroadcastChatMessage("damage ${d.Damage} of ${d.DamageLimit}")
  c.IncDamage(500.0)
  let capped = c.GetDamage().Damage
  c.SetDamage(-5.0)
  let healed = c.GetDamage().Damage
  BroadcastChatMessage("capped ${capped} healed ${healed}")
}

on ChatCommand("ammo", "Counts ammo") -> (controller, arguments) {
  let c = controller.CharacterOf()
  c.SetAmmo($Ammo/Light, 10)
  c.GrantAmmo($Ammo/Light, 5)
  c.GrantAmmo($Ammo/Arrow, 2)
  c.SetWeaponChamberAmmo($Ammo/Light, 0, 6)
  c.IncWeaponChamberAmmo($Ammo/Light, 0, -2)
  let light = c.GetAmmo($Ammo/Light)
  let arrow = c.GetAmmo($Ammo/Arrow)
  let chamber = c.GetWeaponChamberAmmo($Ammo/Light, 0)
  let other = c.GetWeaponChamberAmmo($Ammo/Light, 1)
  BroadcastChatMessage("ammo ${light} ${arrow} chamber ${chamber} ${other}")
}

on ChatCommand("inv", "Fills your inventory") -> (controller, arguments) {
  let c = controller.CharacterOf()
  c.GiveWeapon($Item/pistol, 0)
  c.SetInventoryItem($Item/bow, 1)
  c.AddInventoryItem($Item/bow)
  c.AddInventoryItemAdv($Item/bazooka, damage = 2.0)
  c.SetInventoryItemAdv($Item/bazooka, slot = 5)
  let pistol = c.GetInventoryEntry(0)
  let bow = c.GetInventoryEntry(1)
  let bow2 = c.GetInventoryEntry(2)
  let bazooka = c.GetInventoryEntry(3)
  let bazooka2 = c.GetInventoryEntry(5)
  let none = c.GetInventoryEntry(4)
  let none2 = c.GetInventoryEntry(9)
  BroadcastChatMessage("same ${bow.Item == bow2.Item} ${bazooka.Item == bazooka2.Item} ${none.Item == none2.Item}")
  BroadcastChatMessage("differ ${pistol.Item != bow.Item} ${bow.Item != none.Item}")
  BroadcastChatMessage("slot ${c.GetCurrentInventorySlot()}")
}

on ChatCommand("entry", "Adds a configured entry") -> (controller, arguments) {
  let c = controller.CharacterOf()
  c.AddInventoryEntry(item = $Item/bow, count = 2)
  c.AddInventoryItem($Item/bow)
  let entry = c.GetInventoryEntry(0)
  let bow = c.GetInventoryEntry(1)
  let none = c.GetInventoryEntry(2)
  BroadcastChatMessage("entry ${entry.Item == bow.Item} ${entry.Item != none.Item}")
}

on ChatCommand("rule", "Gives, reads and takes a player rule") -> (controller, arguments) {
  let c = controller.CharacterOf()
  let before = c.HasPlayerRule($Rule/HealthRegeneration)
  c.AddPlayerRule($Rule/HealthRegeneration)
  c.SetPlayerRuleProperty($Rule/HealthRegeneration/RegenPerSecond, 2.5)
  let regen = c.GetPlayerRuleProperty($Rule/HealthRegeneration/RegenPerSecond)
  let had = c.HasPlayerRule($Rule/HealthRegeneration)
  c.RemovePlayerRule($Rule/HealthRegeneration)
  let after = c.HasPlayerRule($Rule/HealthRegeneration)
  BroadcastChatMessage("rule ${before} ${had} ${regen} ${after}")
  // Without a copy of the rule, a property write gives the player one first.
  c.SetPlayerRuleProperty($Rule/HealthRegeneration/RegenPerSecond, 1.0)
  let copied = c.HasPlayerRule($Rule/HealthRegeneration)
  let set = c.GetPlayerRuleProperty($Rule/HealthRegeneration/RegenPerSecond)
  BroadcastChatMessage("copied ${copied} ${set}")
}

on ChatCommand("teamrule", "Gives your team a rule") -> (controller, arguments) {
  let c = controller.CharacterOf()
  let team = c.GetTeam()
  let before = team.HasTeamRule($Rule/HealthRegeneration)
  // Without a copy of the rule, a property write gives the team one first.
  team.SetTeamRuleProperty($Rule/HealthRegeneration/RegenPerSecond, 3.0)
  let had = team.HasTeamRule($Rule/HealthRegeneration)
  // A player without their own copy is under their team's.
  let inherited = c.GetPlayerRuleProperty($Rule/HealthRegeneration/RegenPerSecond)
  c.AddPlayerRule($Rule/HealthRegeneration)
  let copied = c.GetPlayerRuleProperty($Rule/HealthRegeneration/RegenPerSecond)
  c.SetPlayerRuleProperty($Rule/HealthRegeneration/RegenPerSecond, 4.0)
  let mine = c.GetPlayerRuleProperty($Rule/HealthRegeneration/RegenPerSecond)
  let teams = team.GetTeamRuleProperty($Rule/HealthRegeneration/RegenPerSecond)
  team.RemoveTeamRule($Rule/HealthRegeneration)
  let after = team.HasTeamRule($Rule/HealthRegeneration)
  BroadcastChatMessage("team rule ${before} ${had} ${inherited} ${copied} ${mine} ${teams} ${after}")
}

on ChatCommand("aim", "Says where you aim") -> (controller, arguments) {
  let aim = controller.CharacterOf().GetAim()
  BroadcastChatMessage("aim from ${aim.Origin} toward ${aim.Direction}")
}

on ChatCommand("hint", "Shows a hint") -> (controller, arguments) {
  let c = controller.CharacterOf()
  c.ShowHint("Welcome", "Press E to interact")
  c.SetTempPermission("Fly", true)
  c.SetTempPermission("Fly", false)
}
