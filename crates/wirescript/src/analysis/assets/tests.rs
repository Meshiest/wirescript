use super::*;

#[test]
fn asset_type_for_port_maps_known_asset_params() {
    assert_eq!(asset_type_for_port("Font"), Some("BrickFontDescriptor"));
    assert_eq!(asset_type_for_port("ItemTypeIfItem"), Some(ITEM));
    assert_eq!(
        asset_type_for_port("ProjectileOverride"),
        Some("BRWeaponProjectile")
    );
    // Wire-input / non-asset ports have no mapping.
    assert_eq!(asset_type_for_port("IgnoreEntity"), None);
    assert_eq!(asset_type_for_port("Team"), None);
    // Every mapped type is actually present in the catalog.
    for port in ["Font", "ItemType", "ProjectileOverride", "AudioDescriptor"] {
        let ty = asset_type_for_port(port).unwrap();
        assert!(asset_type_exists(ty), "{ty} not in catalog");
        assert!(!asset_names(ty).is_empty(), "{ty} has no names");
    }
}

/// The component gates' Component Type setting, as the game's dropdown lists
/// it (every component a player can add, minus Input Splitter, which has no
/// category), spelled as its display name without spaces.
const DROPDOWN: [&str; 33] = [
    "AttachedZone",
    "Audio",
    "BotSpawn",
    "BrickPropertyChanger",
    "Button",
    "CheckPoint",
    "Damage",
    "DirectionalAerodynamicSurface",
    "Draggable",
    "ExplodeWhenDestroyed",
    "ExplosionSpawner",
    "GoalPoint",
    "Gyroscope",
    "Interactable",
    "OneShotAudioPlayer",
    "PickupBrick",
    "PickupEntity",
    "PickupItem",
    "PickupPrefab",
    "PointLight",
    "PrefabSpawn",
    "ProjectileSpawner",
    "ReadBrick",
    "Seat",
    "SpawnPoint",
    "SpotLight",
    "Switch",
    "Target",
    "TeleportDestination",
    "TextDecal",
    "Thruster",
    "Touch",
    "Weight",
];

#[test]
fn dollar_completion_offers_components() {
    assert!(asset_types().contains(&COMPONENT));
    assert!(asset_type_exists(COMPONENT));
    assert_eq!(asset_type_for_port("ComponentType"), Some(COMPONENT));
}

#[test]
fn component_names_are_exactly_the_dropdown() {
    let mut got = asset_names(COMPONENT);
    let mut want = DROPDOWN.to_vec();
    got.sort_unstable();
    want.sort_unstable();
    assert_eq!(got, want);
    assert!(!asset_exists(COMPONENT, "InputSplitter"));
    assert!(asset_exists(COMPONENT, "PointLight"));
}

/// `$Rule/` completes the player rules by their labels, and
/// `$Rule/<name>/` that rule's properties.
#[test]
fn rule_references_complete_rules_and_properties() {
    assert!(asset_types().contains(&RULE));
    assert_eq!(asset_type_for_port("RuleType"), Some(RULE));
    let rules = asset_names(RULE);
    for r in ["HealthRegeneration", "DropInventoryOnDeath", "WaterDamage"] {
        assert!(rules.contains(&r), "{r} in {rules:?}");
    }
    assert!(asset_names("Rule/HealthRegeneration").contains(&"RegenPerSecond"));
    assert!(asset_exists(RULE, "WaterDamage/DamagePerSecond"));
    assert!(!asset_exists(RULE, "WaterDamage/Speed"));
    assert!(asset_names("Rule/InfiniteAmmo").contains(&"bNoAmmoNeeded"));
}

/// `$Component/PointLight/` completes the light's properties.
#[test]
fn a_component_path_completes_its_properties() {
    let props = asset_names("Component/PointLight");
    for p in ["Brightness", "Color", "Radius", "bEnabled"] {
        assert!(props.contains(&p), "{p} in {props:?}");
    }
    assert!(asset_exists(COMPONENT, "PointLight/Brightness"));
    assert!(!asset_exists(COMPONENT, "PointLight/Volume"));
    assert!(asset_names("Component/NotAThing").is_empty());
}

#[test]
fn environment_paths_complete_names_then_properties() {
    let labels = |src: &str| -> Vec<String> {
        let col = src.chars().count();
        environment_completions(src, 0, col)
            .unwrap_or_default()
            .into_iter()
            .map(|(l, _)| l)
            .collect()
    };
    let envs = labels("let t = Environment.");
    assert_eq!(
        envs,
        vec!["Ambience", "Ground", "Sky", "Lighting", "Universe", "Water"]
    );
    let sky = environment_completions("let t = Environment.Sky.Ti", 0, 26).unwrap();
    assert!(
        sky.iter().any(|(l, d)| l == "TimeOfDay" && d == "float"),
        "{sky:?}"
    );
    assert!(
        sky.iter().any(|(l, d)| l == "SkyColor" && d == "color"),
        "{sky:?}"
    );
    assert!(environment_completions("let t = other.Sky.", 0, 18).is_none());
}

#[test]
fn a_component_reference_completes_its_properties() {
    let items = component_member_completions("Component<PointLight>").unwrap();
    assert!(
        items.iter().any(|(l, d)| l == "Brightness" && d == "float"),
        "{items:?}"
    );
    assert!(
        !items.iter().any(|(l, _)| l == "Remove"),
        "the gate removes by brick, not by reference"
    );
    assert!(component_member_completions("Component<Lamp>").is_none());
    assert!(component_member_completions("int").is_none());
}

#[test]
fn short_types_name_music_and_ammo() {
    assert!(asset_types().contains(&MUSIC));
    assert!(asset_types().contains(&AMMO));
    assert!(asset_exists(AMMO, "Light"));
    assert!(asset_exists(AMMO, "light"));
    assert!(asset_exists(AMMO, "Mana"));
    assert!(asset_exists(AMMO, "base:resources/ammo_light"));
    assert!(!asset_exists(AMMO, "WeaponResource_Ammo_Light"));
    assert!(asset_names(AMMO).contains(&"light"));
    assert!(asset_exists(MUSIC, "MUS_APX_Allegro"));
    assert_eq!(asset_type_for_port("Resource"), Some(AMMO));
}

#[test]
fn short_refs_are_stored_as_the_game_names_them() {
    let stored = |ty, name| stored_ref(ty, name);
    assert_eq!(
        stored(AMMO, "Light"),
        (
            "BRWeaponResource".into(),
            "base:resources/ammo_light".into()
        )
    );
    // Not every weapon resource is ammo.
    assert_eq!(
        stored(AMMO, "Mana"),
        ("BRWeaponResource".into(), "base:resources/mana".into())
    );
    // The full ID still works.
    assert_eq!(
        stored(AMMO, "base:resources/ammo_heavy"),
        (
            "BRWeaponResource".into(),
            "base:resources/ammo_heavy".into()
        )
    );
    assert_eq!(
        stored(MUSIC, "MUS_APX_Allegro"),
        ("MusicDescriptor".into(), "MUS_APX_Allegro".into())
    );
    // Any other reference is stored as written.
    assert_eq!(
        stored("BrickFontDescriptor", "Aaaiight"),
        ("BrickFontDescriptor".into(), "Aaaiight".into())
    );
}

/// A content ID reference may give the full ID, leave out `base:`, or give
/// just its short name; a save stores the full ID.
#[test]
fn content_id_refs_take_the_full_id_a_base_less_id_or_a_short_name() {
    let pistol = ("BRItemBase".to_string(), "base:weapons/pistol".to_string());
    for name in ["base:weapons/pistol", "weapons/pistol", "pistol", "Pistol"] {
        assert!(asset_exists("BRItemBase", name), "{name}");
        assert_eq!(stored_ref("BRItemBase", name), pistol, "{name}");
    }
    assert!(asset_names("BRItemBase").contains(&"pistol"));
    // `$Item` is the editor's name for items; `$BRItemBase` still works.
    for name in ["base:weapons/pistol", "weapons/pistol", "pistol"] {
        assert_eq!(stored_ref(ITEM, name), pistol, "{name}");
    }
    assert!(asset_types().contains(&ITEM));
    assert!(!asset_types().contains(&"BRItemBase"));
    assert!(asset_type_exists("BRItemBase"));
    assert!(!asset_exists("BRItemBase", "Weapon_Pistol"));
    assert!(!asset_exists("BRItemBase", "base:weapons/no_such_gun"));
    assert!(!asset_exists("BRItemBase", "other/pistol"));
    // A mod's own content is defined at run time, so any of its IDs is taken
    // and stored as written.
    let modded = "my_mod:weapons/overcharge_pistol";
    assert!(asset_exists("BRItemBase", modded));
    assert_eq!(
        stored_ref("BRItemBase", modded),
        ("BRItemBase".into(), modded.into())
    );
    assert!(asset_exists("BRPickupBase", "health_small"));
    assert!(asset_exists("BRWeaponProjectile", "projectiles/amr"));
}
