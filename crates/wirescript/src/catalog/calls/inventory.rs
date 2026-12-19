//! Inventory and ammo calls.

use super::*;

pub(super) fn register(m: &mut HashMap<&'static str, CallSpec>) {
    // Character inventory
    // `char.GiveWeapon($Item/pistol, slot)` sets an inventory slot
    // to an item asset, carried as the nested EntryPlan.ItemTypeIfItem that the
    // emitter builds.
    m.insert(
        "GiveWeapon",
        character_exec(
            "GiveWeapon",
            gc::CHARACTER_SET_INVENTORY_ENTRY,
            vec![
                CallParam::req("character", WirePort::Character, Type::Character),
                CallParam::req("weapon", WirePort::ItemTypeIfItem, Type::Entity),
                CallParam::opt("slot", WirePort::Slot, Type::Int),
            ],
            vec![],
        ),
    );

    // `char.AddInventoryEntry(prefab = $./tree.brz, count = 3)` appends one
    // entry built from its settings: exactly one of an item, a brick, an entity
    // type or a prefab (typecheck's WS028), all constant. The emitter writes it
    // as the gate's `Entry` (a `BRInventoryEntryVariant`); these ports name
    // fields of that entry, not of the gate.
    m.insert(
        "AddInventoryEntry",
        character_exec(
            "AddInventoryEntry",
            gc::CHARACTER_ADD_INVENTORY_ENTRY,
            vec![
                CallParam::req("character", WirePort::Character, Type::Character),
                CallParam::opt("item", WirePort::ItemType, Type::Entity),
                CallParam::opt("brick", WirePort::BrickAsset, Type::Entity),
                CallParam::opt("entityType", WirePort::EntityType, Type::Entity),
                CallParam::opt("prefab", WirePort::Prefab, Type::PrefabRef),
                CallParam::opt("size", WirePort::ProceduralSize, Type::Vector),
                CallParam::opt("count", WirePort::Count, Type::Int),
            ],
            vec![],
        ),
    );

    // Character inventory family
    // Asset args ($Item/..., $BrickTypeAsset/..., entity types) inline
    // into the gate's class/object data fields (like GiveWeapon).
    m.insert(
        "AddInventoryItem",
        character_exec(
            "AddInventoryItem",
            gc::CHARACTER_ADD_INVENTORY_ITEM,
            vec![
                CallParam::req("character", WirePort::Character, Type::Character),
                CallParam::req("item", WirePort::Item, Type::Entity),
            ],
            vec![],
        ),
    );
    m.insert(
        "SetInventoryItem",
        character_exec(
            "SetInventoryItem",
            gc::CHARACTER_SET_INVENTORY_ITEM,
            vec![
                CallParam::req("character", WirePort::Character, Type::Character),
                CallParam::req("item", WirePort::Item, Type::Entity),
                CallParam::opt("slot", WirePort::Slot, Type::Int),
            ],
            vec![],
        ),
    );
    m.insert(
        "AddInventoryBrick",
        character_exec(
            "AddInventoryBrick",
            gc::CHARACTER_ADD_INVENTORY_BRICK,
            vec![
                CallParam::req("character", WirePort::Character, Type::Character),
                CallParam::req("brick", WirePort::BrickAsset, Type::Entity),
                CallParam::opt("size", WirePort::ProceduralSize, Type::Vector),
                CallParam::opt("count", WirePort::Count, Type::Int),
            ],
            vec![],
        ),
    );
    m.insert(
        "SetInventoryBrick",
        character_exec(
            "SetInventoryBrick",
            gc::CHARACTER_SET_INVENTORY_BRICK,
            vec![
                CallParam::req("character", WirePort::Character, Type::Character),
                CallParam::req("brick", WirePort::BrickAsset, Type::Entity),
                CallParam::opt("slot", WirePort::Slot, Type::Int),
                CallParam::opt("size", WirePort::ProceduralSize, Type::Vector),
                CallParam::opt("count", WirePort::Count, Type::Int),
            ],
            vec![],
        ),
    );
    m.insert(
        "AddInventoryEntity",
        character_exec(
            "AddInventoryEntity",
            gc::CHARACTER_ADD_INVENTORY_ENTITY,
            vec![
                CallParam::req("character", WirePort::Character, Type::Character),
                CallParam::req("entityType", WirePort::EntityType, Type::Entity),
                CallParam::opt("count", WirePort::Count, Type::Int),
            ],
            vec![],
        ),
    );
    m.insert(
        "SetInventoryEntity",
        character_exec(
            "SetInventoryEntity",
            gc::CHARACTER_SET_INVENTORY_ENTITY,
            vec![
                CallParam::req("character", WirePort::Character, Type::Character),
                CallParam::req("entityType", WirePort::EntityType, Type::Entity),
                CallParam::opt("slot", WirePort::Slot, Type::Int),
                CallParam::opt("count", WirePort::Count, Type::Int),
            ],
            vec![],
        ),
    );
    m.insert(
        "AddInventoryItemAdv",
        character_exec(
            "AddInventoryItemAdv",
            gc::CHARACTER_ADD_INVENTORY_ITEM_ADV,
            vec![
                CallParam::req("character", WirePort::Character, Type::Character),
                CallParam::req("item", WirePort::ItemType, Type::Entity),
                CallParam::opt("damage", WirePort::DamageMultiplier, Type::Float),
                CallParam::opt("speed", WirePort::WeaponSpeedMultiplier, Type::Float),
                CallParam::opt("scale", WirePort::ItemScale, Type::Float),
                CallParam::opt("itemName", WirePort::ItemNameOverride, Type::String),
                CallParam::opt("projectile", WirePort::ProjectileOverride, Type::Entity),
                CallParam::opt(
                    "projectileScale",
                    WirePort::ProjectileScaleMultiplier,
                    Type::Float,
                ),
                CallParam::opt("overrideColors", WirePort::BOverrideColors, Type::Bool),
                // Config-only (settings menu, not wire inputs): `meshColors` is
                // a color array (`Color[]`), `ammoOverride` the
                // WeaponAmmoOverride nested struct. Both are constant-only.
                CallParam::opt("meshColors", WirePort::MeshColors, mesh_colors_type()),
                CallParam::opt(
                    "ammoOverride",
                    WirePort::WeaponAmmoOverride,
                    ammo_override_type(),
                ),
            ],
            vec![],
        ),
    );
    m.insert(
        "SetInventoryItemAdv",
        character_exec(
            "SetInventoryItemAdv",
            gc::CHARACTER_SET_INVENTORY_ITEM_ADV,
            vec![
                CallParam::req("character", WirePort::Character, Type::Character),
                CallParam::req("item", WirePort::ItemType, Type::Entity),
                CallParam::opt("slot", WirePort::Slot, Type::Int),
                CallParam::opt("damage", WirePort::DamageMultiplier, Type::Float),
                CallParam::opt("speed", WirePort::WeaponSpeedMultiplier, Type::Float),
                CallParam::opt("scale", WirePort::ItemScale, Type::Float),
                CallParam::opt("itemName", WirePort::ItemNameOverride, Type::String),
                CallParam::opt("projectile", WirePort::ProjectileOverride, Type::Entity),
                CallParam::opt(
                    "projectileScale",
                    WirePort::ProjectileScaleMultiplier,
                    Type::Float,
                ),
                CallParam::opt("overrideColors", WirePort::BOverrideColors, Type::Bool),
                // Config-only (settings menu, not wire inputs): `meshColors` is
                // a color array (`Color[]`), `ammoOverride` the
                // WeaponAmmoOverride nested struct. Both are constant-only.
                CallParam::opt("meshColors", WirePort::MeshColors, mesh_colors_type()),
                CallParam::opt(
                    "ammoOverride",
                    WirePort::WeaponAmmoOverride,
                    ammo_override_type(),
                ),
            ],
            vec![],
        ),
    );

    // Character ammo / inventory
    m.insert(
        "GetAmmo",
        character_exec(
            "GetAmmo",
            gc::CHARACTER_GET_AMMO,
            vec![
                CallParam::req("character", WirePort::Character, Type::Character),
                CallParam::req("resource", WirePort::Resource, Type::Entity),
            ],
            vec![CallOutput::plain(WirePort::Amount, Type::Int)],
        ),
    );
    // `char.GrantAmmo(resource, amount)` adds to the character's reserve of
    // that ammo; `SetAmmo` sets it.
    for (name, gate_class) in [
        ("GrantAmmo", gc::CHARACTER_GRANT_AMMO),
        ("SetAmmo", gc::CHARACTER_SET_AMMO),
    ] {
        m.insert(
            name,
            character_exec(
                name,
                gate_class,
                vec![
                    CallParam::req("character", WirePort::Character, Type::Character),
                    CallParam::req("resource", WirePort::Resource, Type::Entity),
                    CallParam::req("amount", WirePort::Amount, Type::Int),
                ],
                vec![],
            ),
        );
    }
    m.insert(
        "GetInventoryEntry",
        character_exec(
            "GetInventoryEntry",
            gc::CHARACTER_GET_INVENTORY_ENTRY,
            vec![
                CallParam::req("character", WirePort::Character, Type::Character),
                CallParam::req("slot", WirePort::Slot, Type::Int),
            ],
            vec![CallOutput::plain(
                WirePort::Item,
                Type::Record(vec![
                    ("Item".into(), Type::Entity),
                    ("BrickAsset".into(), Type::Entity),
                    ("EntityType".into(), Type::Entity),
                ]),
            )],
        ),
    );
    m.insert(
        "GetCurrentInventorySlot",
        character_exec(
            "GetCurrentInventorySlot",
            gc::CHARACTER_GET_CURRENT_INVENTORY_SLOT,
            vec![CallParam::req(
                "character",
                WirePort::Character,
                Type::Character,
            )],
            vec![CallOutput::plain(WirePort::Slot, Type::Int)],
        ),
    );
    m.insert(
        "GetWeaponChamberAmmo",
        character_exec(
            "GetWeaponChamberAmmo",
            gc::CHARACTER_GET_WEAPON_CHAMBER_AMMO,
            vec![
                CallParam::req("character", WirePort::Character, Type::Character),
                CallParam::req("resource", WirePort::Resource, Type::Entity),
                CallParam::req("slot", WirePort::Slot, Type::Int),
            ],
            vec![CallOutput::plain(WirePort::Amount, Type::Int)],
        ),
    );
    m.insert(
        "IncWeaponChamberAmmo",
        character_exec(
            "IncWeaponChamberAmmo",
            gc::CHARACTER_INC_WEAPON_CHAMBER_AMMO,
            vec![
                CallParam::req("character", WirePort::Character, Type::Character),
                CallParam::req("resource", WirePort::Resource, Type::Entity),
                CallParam::req("slot", WirePort::Slot, Type::Int),
                CallParam::req("amount", WirePort::Amount, Type::Int),
            ],
            vec![],
        ),
    );
    m.insert(
        "SetWeaponChamberAmmo",
        character_exec(
            "SetWeaponChamberAmmo",
            gc::CHARACTER_SET_WEAPON_CHAMBER_AMMO,
            vec![
                CallParam::req("character", WirePort::Character, Type::Character),
                CallParam::req("resource", WirePort::Resource, Type::Entity),
                CallParam::req("slot", WirePort::Slot, Type::Int),
                CallParam::req("amount", WirePort::Amount, Type::Int),
            ],
            vec![],
        ),
    );

    m.insert(
        "ItemToPickup",
        expr_recv(
            "ItemToPickup",
            gc::EXPR_ITEM_TO_PICKUP,
            Type::Entity,
            vec![CallParam::req("item", WirePort::Input, Type::Entity)],
            WirePort::Output,
            Type::Entity,
        ),
    );
}

/// `meshColors` config type: an array of colors (`Color[]`) for the
/// `AddInventoryItemAdv` / `SetInventoryItemAdv` `MeshColors` data field.
fn mesh_colors_type() -> Type {
    Type::Array(Box::new(Type::Color))
}

/// `ammoOverride` config type: the `WeaponAmmoOverride` nested struct as a record
/// `{ overrideStartingAmmo: bool, resources: [{ loaded: int, reserve: int }] }`.
/// Constant-only; validated and folded at the call site.
fn ammo_override_type() -> Type {
    Type::Record(vec![
        ("overrideStartingAmmo".into(), Type::Bool),
        (
            "resources".into(),
            Type::Array(Box::new(Type::Record(vec![
                ("loaded".into(), Type::Int),
                ("reserve".into(), Type::Int),
            ]))),
        ),
    ])
}
