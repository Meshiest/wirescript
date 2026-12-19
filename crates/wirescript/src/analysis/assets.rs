//! External asset catalog access, sourced from the brdb-embedded asset table
//! (`brdb::assets::external`) and the zoo's asset catalog. Used for
//! `$AssetType/AssetName` completion and validation.
//!
//! The game names items, pickups, projectiles and weapon resources by content
//! ID (`base:weapons/pistol`). A reference to one may give the full ID, leave
//! out the game's own `base:` package (`$Item/weapons/pistol`), or give just
//! its short name, the ID's last segment (`$Item/pistol`).

/// The `$` reference type for a component type (`$Component/PointLight`), the
/// setting the component gates take, and for one of its properties
/// (`$Component/PointLight/Brightness`). Its names come from the gate catalog
/// (`catalog::component_types`), not the external asset table.
pub const COMPONENT: &str = "Component";

/// The `$` reference type for a rule type (`$Rule/HealthRegeneration`), the
/// setting the player and team rule gates take, and for one of its properties
/// (`$Rule/HealthRegeneration/RegenPerSecond`). Its names come from the property
/// map's rules (`properties::rule_names`).
pub const RULE: &str = "Rule";

/// The `$` reference type for a music track (`$Music/MUS_APX_Allegro`), the
/// game's `MusicDescriptor` assets.
pub const MUSIC: &str = "Music";

/// The `$` reference type for an item (`$Item/pistol`), the game's
/// `BRItemBase` assets. `$BRItemBase/...` still names them, but the editor
/// offers only `$Item/`.
pub const ITEM: &str = "Item";

/// The `$` reference type for an ammo type (`$Ammo/Light`), the game's
/// `BRWeaponResource` assets by short name with its `ammo_` dropped
/// (`base:resources/ammo_light`), or for the few that are not ammo, the short
/// name itself (`$Ammo/Mana`).
pub const AMMO: &str = "Ammo";

/// The asset types the game names by content ID (`package:path`).
const CONTENT_ID_TYPES: &[&str] = &[
    "BRItemBase",
    "BRPickupBase",
    "BRWeaponProjectile",
    "BRWeaponResource",
];

/// The package of the game's own content, which a reference may leave out.
const BASE_PACKAGE: &str = "base";

fn is_content_id_type(primary: &str) -> bool {
    CONTENT_ID_TYPES.contains(&primary)
}

/// A content ID's short name, its last segment: `pistol` for
/// `base:weapons/pistol`.
fn short_name(id: &str) -> &str {
    id.rsplit(['/', ':']).next().unwrap_or(id)
}

/// Whether `name` is a full content ID from a package other than the game's
/// own, which a mod defines at run time and so no catalog lists.
fn is_mod_content_id(name: &str) -> bool {
    name.split_once(':').is_some_and(|(package, path)| {
        package != BASE_PACKAGE && !package.is_empty() && !path.is_empty()
    })
}

/// The known content ID that `name` refers to: the full ID, the ID without
/// `base:`, or a short name (ASCII case ignored) that one ID alone has once one
/// of `prefixes` is dropped from it.
fn resolve_content_id<'a>(known: &'a [String], name: &str, prefixes: &[&str]) -> Option<&'a str> {
    let base = format!("{BASE_PACKAGE}:{name}");
    if let Some(id) = known.iter().find(|id| **id == name || **id == base) {
        return Some(id);
    }
    if name.contains(['/', ':']) {
        return None;
    }
    let mut matches = known.iter().filter(|id| {
        let short = short_name(id);
        prefixes.iter().any(|p| {
            short
                .strip_prefix(p)
                .is_some_and(|s| s.eq_ignore_ascii_case(name))
        })
    });
    let id = matches.next()?;
    matches.next().is_none().then_some(id.as_str())
}

/// A short `$` reference type: the game's primary asset type it stands for,
/// and the prefixes the game's asset names (for a content ID type, their short
/// names) carry that the short names drop, tried in order.
struct ShortType {
    name: &'static str,
    primary: &'static str,
    prefixes: &'static [&'static str],
}

const SHORT_TYPES: &[ShortType] = &[
    ShortType {
        name: MUSIC,
        primary: "MusicDescriptor",
        prefixes: &[""],
    },
    ShortType {
        name: ITEM,
        primary: "BRItemBase",
        prefixes: &[""],
    },
    ShortType {
        name: AMMO,
        primary: "BRWeaponResource",
        prefixes: &["ammo_", ""],
    },
];

fn short_type(asset_type: &str) -> Option<&'static ShortType> {
    SHORT_TYPES.iter().find(|t| t.name == asset_type)
}

/// The asset names of the zoo's asset catalog (`data/asset_inventory.simple.json`)
/// for a primary asset type, for the types brdb's external asset table lacks.
fn inventory_names(primary: &str) -> &'static [String] {
    use std::collections::HashMap;
    use std::sync::OnceLock;
    static NAMES: OnceLock<HashMap<String, Vec<String>>> = OnceLock::new();
    let names = NAMES.get_or_init(|| {
        let json: serde_json::Value =
            serde_json::from_str(include_str!("../../data/asset_inventory.simple.json"))
                .expect("asset_inventory.simple.json is valid JSON");
        let types = json["assetTypes"].as_array().cloned().unwrap_or_default();
        types
            .iter()
            .filter_map(|t| {
                let names = t["assets"]
                    .as_array()?
                    .iter()
                    .filter_map(|a| a["name"].as_str().map(str::to_string))
                    .collect();
                Some((t["type"].as_str()?.to_string(), names))
            })
            .collect()
    });
    names.get(primary).map_or(&[], Vec::as_slice)
}

/// The asset type and name a save stores for the reference `$asset_type/asset_name`:
/// a short type ([`ITEM`], [`MUSIC`], [`AMMO`]) becomes the game's own type, and its name
/// gets back the prefix it dropped (`$Ammo/Light` is
/// `BRWeaponResource/base:resources/ammo_light`). A content ID type's name
/// becomes the full ID (`$Item/pistol` is `base:weapons/pistol`). Every
/// other reference, and a name no asset has, is stored as written.
pub fn stored_ref(asset_type: &str, asset_name: &str) -> (String, String) {
    let (primary, prefixes) = match short_type(asset_type) {
        Some(short) => (short.primary, short.prefixes),
        None => (asset_type, &[""][..]),
    };
    if is_content_id_type(primary) {
        let name = resolve_content_id(inventory_names(primary), asset_name, prefixes)
            .unwrap_or(asset_name);
        return (primary.to_string(), name.to_string());
    }
    let Some(short) = short_type(asset_type) else {
        return (asset_type.to_string(), asset_name.to_string());
    };
    let known = inventory_names(short.primary);
    let name = std::iter::once(String::new())
        .chain(short.prefixes.iter().map(|p| (*p).to_string()))
        .map(|p| format!("{p}{asset_name}"))
        .find(|n| known.contains(n))
        .unwrap_or_else(|| format!("{}{asset_name}", short.prefixes[0]));
    (short.primary.to_string(), name)
}

/// Every external asset type name the editor offers (`BrickAudioDescriptor`
/// and so on), the short types ([`ITEM`], [`MUSIC`], [`AMMO`]), [`COMPONENT`]
/// and [`RULE`]. A primary type a short type stands for in full
/// (`BRItemBase`, which [`ITEM`] replaces) is left out, though it still names
/// its assets.
pub fn asset_types() -> Vec<&'static str> {
    brdb::assets::external::ASSET_TYPES
        .iter()
        .map(|(ty, _)| *ty)
        .filter(|ty| *ty != "BRItemBase")
        .chain(SHORT_TYPES.iter().map(|t| t.name))
        .chain([COMPONENT, RULE])
        .collect()
}

/// Asset names of a given type, or empty if the type is unknown. A content ID
/// type's names are its short names (`pistol`). For
/// [`COMPONENT`] the "type" may also be `Component/<name>`, whose names are
/// that component's properties, and for [`RULE`] `Rule/<name>`, whose names are
/// that rule's properties.
pub fn asset_names(asset_type: &str) -> Vec<&'static str> {
    use crate::catalog::properties;
    if asset_type == RULE {
        return properties::rule_names()
            .iter()
            .map(|(n, _)| n.as_str())
            .collect();
    }
    if let Some(name) = asset_type
        .strip_prefix(RULE)
        .and_then(|r| r.strip_prefix('/'))
    {
        return properties::rule_by_name(name).map_or_else(Vec::new, |r| {
            r.properties.iter().map(|p| p.name.as_str()).collect()
        });
    }
    if asset_type == COMPONENT {
        return crate::catalog::component_types()
            .iter()
            .map(|o| o.name.as_str())
            .collect();
    }
    if let Some(name) = asset_type
        .strip_prefix(COMPONENT)
        .and_then(|r| r.strip_prefix('/'))
    {
        return match crate::catalog::component_type(name) {
            Some(o) => crate::catalog::component_properties(o.class)
                .into_iter()
                .map(|p| p.name)
                .collect(),
            None => Vec::new(),
        };
    }
    let primary = short_type(asset_type).map_or(asset_type, |s| s.primary);
    if is_content_id_type(primary) {
        let prefixes = short_type(asset_type).map_or(&[""][..], |s| s.prefixes);
        return inventory_names(primary)
            .iter()
            .map(|id| {
                let short = short_name(id);
                prefixes
                    .iter()
                    .find_map(|p| short.strip_prefix(p))
                    .unwrap_or(short)
            })
            .collect();
    }
    if let Some(short) = short_type(asset_type) {
        return inventory_names(short.primary)
            .iter()
            .map(|n| {
                short
                    .prefixes
                    .iter()
                    .find_map(|p| n.strip_prefix(p))
                    .unwrap_or(n)
            })
            .collect();
    }
    brdb::assets::external::ASSET_TYPES
        .iter()
        .find(|(ty, _)| *ty == asset_type)
        .map(|(_, names)| names.iter().map(std::convert::AsRef::as_ref).collect())
        .unwrap_or_default()
}

/// Completions for a content ID typed past its package or a `/`
/// (`$Item/base:weap`): the rest of each known ID after the typed text up to
/// its last `:` or `/`, with or without `base:`. `None` for any other type, or
/// a name with neither.
pub fn content_id_completions(asset_type: &str, typed: &str) -> Option<Vec<&'static str>> {
    let primary = short_type(asset_type).map_or(asset_type, |s| s.primary);
    if !is_content_id_type(primary) {
        return None;
    }
    let head = &typed[..typed.rfind([':', '/'])? + 1];
    let base = format!("{BASE_PACKAGE}:{head}");
    Some(
        inventory_names(primary)
            .iter()
            .filter_map(|id| {
                id.strip_prefix(head)
                    .or_else(|| id.strip_prefix(base.as_str()))
            })
            .collect(),
    )
}

pub fn asset_type_exists(asset_type: &str) -> bool {
    asset_type == COMPONENT
        || asset_type == RULE
        || short_type(asset_type).is_some()
        || brdb::assets::external::ASSET_TYPES
            .iter()
            .any(|(ty, _)| *ty == asset_type)
}

/// Whether `$asset_type/asset_name` names a known asset. A content ID type
/// takes any of the forms [`stored_ref`] resolves, and any full ID of a mod's
/// package, since mods define theirs at run time.
pub fn asset_exists(asset_type: &str, asset_name: &str) -> bool {
    let primary = short_type(asset_type).map_or(asset_type, |s| s.primary);
    if is_content_id_type(primary) {
        let prefixes = short_type(asset_type).map_or(&[""][..], |s| s.prefixes);
        return is_mod_content_id(asset_name)
            || resolve_content_id(inventory_names(primary), asset_name, prefixes).is_some();
    }
    match asset_name.split_once('/') {
        Some((component, property)) if asset_type == COMPONENT => {
            asset_names(&format!("{COMPONENT}/{component}")).contains(&property)
        }
        Some((rule, property)) if asset_type == RULE => {
            asset_names(&format!("{RULE}/{rule}")).contains(&property)
        }
        _ => asset_names(asset_type).contains(&asset_name),
    }
}

/// The external asset type an asset config parameter expects, keyed by the gate
/// port it wires into, so `font = <here>` or `weapon = <here>` completes the
/// right `$Type/Name` references. Only ports whose asset type is in the catalog
/// are mapped.
pub fn asset_type_for_port(port: &str) -> Option<&'static str> {
    Some(match port {
        "Font" => "BrickFontDescriptor",
        "ItemType" | "ItemTypeIfItem" | "Item" => ITEM,
        "ProjectileOverride" => "BRWeaponProjectile",
        "AudioDescriptor" => "BrickOneShotAudioDescriptor",
        "ComponentType" => COMPONENT,
        "RuleType" => RULE,
        "Resource" => AMMO,
        _ => return None,
    })
}

#[cfg(test)]
mod tests;

/// Completions for an `Environment.<env>.<property>` path being typed at
/// `(line, col)`: the environment names after `Environment.`, and that
/// environment's properties (with their types) after `Environment.<env>.`.
/// `None` when the cursor is not in such a path. Each item is
/// `(label, detail)`.
pub fn environment_completions(
    source: &str,
    line: usize,
    col: usize,
) -> Option<Vec<(String, String)>> {
    use crate::catalog::properties::{self, PropertyType};
    use crate::typecheck::props::{ENVIRONMENT, environment_by_label, environment_names};
    let l = source.lines().nth(line)?;
    let col_idx = l.char_indices().nth(col).map(|(i, _)| i).unwrap_or(l.len());
    let before = &l[..col_idx];
    let start = before
        .rfind(|c: char| !(c.is_alphanumeric() || c == '_' || c == '.'))
        .map(|i| i + before[i..].chars().next().map_or(1, char::len_utf8))
        .unwrap_or(0);
    let segments: Vec<&str> = before[start..].split('.').collect();
    match segments.as_slice() {
        [ENVIRONMENT, _typed] => Some(
            environment_names()
                .into_iter()
                .map(|name| {
                    let detail = environment_by_label(&name)
                        .map_or(String::new(), |e| format!("environment `{}`", e.option));
                    (name, detail)
                })
                .collect(),
        ),
        [ENVIRONMENT, env, _typed] => {
            let e = environment_by_label(env)?;
            Some(
                e.properties
                    .iter()
                    .map(|p| {
                        let detail = match properties::property_type(p) {
                            PropertyType::Value(t) => crate::analysis::types::type_str(&t),
                            PropertyType::Enum(en) => {
                                format!("int ({})", crate::catalog::clean_game_enum_type(&en))
                            }
                            PropertyType::Unsupported(why) => format!("unsupported: {why}"),
                        };
                        (p.name.clone(), detail)
                    })
                    .collect(),
            )
        }
        _ => None,
    }
}

/// Member completions on a component reference of type `ty`
/// (`Component<PointLight>`): its properties, with their types.
/// `None` for any other type. Each item is `(label, detail)`.
pub fn component_member_completions(ty: &str) -> Option<Vec<(String, String)>> {
    use crate::catalog::properties::{self, PropertyType};
    let name = ty.strip_prefix("Component<")?.strip_suffix('>')?;
    let class = crate::catalog::component_type(name)?.class;
    let c = properties::component(class)?;
    let out: Vec<(String, String)> = c
        .properties
        .iter()
        .map(|p| {
            let detail = match properties::property_type(p) {
                PropertyType::Value(t) => crate::analysis::types::type_str(&t),
                PropertyType::Enum(en) => format!("int ({en})"),
                PropertyType::Unsupported(why) => format!("unsupported: {why}"),
            };
            (p.name.clone(), detail)
        })
        .collect();
    Some(out)
}
