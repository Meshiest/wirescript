use super::*;
use brdb::schema::WireValue;
use brdb::{BString, BrickType, WireConnection};

use super::labels::{chip_is_closed, microchip_io_label};
use super::module::resolve_var_label;
use super::variants::{
    array_element_type, array_from_literals, literal_to_wire_value,
    literal_to_wire_value_or_default, map_from_literals, map_from_type, reshape_literal_for_struct,
    rotator_to_quat, var_type_to_wire_value,
};
use crate::collections::HashMap;
use crate::intern::sym;
use crate::ir::build::{AddNodeOpts, ModuleBuilder, port_ref};
use crate::ir::port_registry::WirePort;
use crate::ir::{GateIO, Literal, Node, NodeId, PortSpec, Type, Wire, gate_class as gc};

const DISPLAY_TEXT: &str = "BCSComponentVertex_Exec_PlayerState_DisplayText";

fn empty_ctx() -> EmitContext {
    EmitContext::new(None, None, &crate::ir::ProgramSettings::default(), 0)
}

/// A gate reading a var through a rerouter must still resolve the var's
/// name for its tag, and a rerouter with nothing upstream (a bus lane
/// node, which has no IR node and so no `wire_sources` entry) must end
/// the walk rather than spin.
#[test]
fn var_label_walk_follows_rerouter_hops() {
    let var = NodeId::fresh();
    let hop = NodeId::fresh();
    let second_hop = NodeId::fresh();
    let mut ctx = empty_ctx();
    ctx.var_labels.insert(var, "count".to_string());
    ctx.class_index.insert(hop, gc::REROUTER);
    ctx.class_index.insert(second_hop, gc::REROUTER);
    ctx.wire_sources.insert((hop, WirePort::RerInput), var);
    ctx.wire_sources
        .insert((second_hop, WirePort::RerInput), hop);

    assert_eq!(
        resolve_var_label(&ctx, second_hop).map(String::as_str),
        Some("count")
    );

    let dangling = NodeId::fresh();
    ctx.class_index.insert(dangling, gc::REROUTER);
    assert_eq!(resolve_var_label(&ctx, dangling), None);
}

#[test]
fn var_values_cover_all_wire_value_alternatives() {
    // A var can hold any WireValue alternative, defaulted by its type.
    assert!(matches!(
        var_type_to_wire_value(Some(&Type::Bool)),
        WireValue::Bool(false)
    ));
    assert!(matches!(
        var_type_to_wire_value(Some(&Type::Int)),
        WireValue::Int(0)
    ));
    assert!(matches!(
        var_type_to_wire_value(Some(&Type::Float)),
        WireValue::Number(_)
    ));
    assert!(matches!(
        var_type_to_wire_value(Some(&Type::String)),
        WireValue::Str(_)
    ));
    assert!(matches!(
        var_type_to_wire_value(Some(&Type::Vector)),
        WireValue::Vector { .. }
    ));
    assert!(matches!(
        var_type_to_wire_value(Some(&Type::Rotator)),
        WireValue::Rotator { .. }
    ));
    assert!(matches!(
        var_type_to_wire_value(Some(&Type::Quat)),
        WireValue::Quat { w, .. } if w == 1.0
    ));
    assert!(matches!(
        var_type_to_wire_value(Some(&Type::Color)),
        WireValue::LinearColor { .. }
    ));
    assert!(matches!(
        var_type_to_wire_value(Some(&Type::Entity)),
        WireValue::Object
    ));
    // Literal initializers convert to the matching alternative.
    assert!(matches!(
        literal_to_wire_value(&Literal::String("x".into())),
        Some(WireValue::Str(_))
    ));
    assert_eq!(
        literal_to_wire_value(&Literal::Vector {
            x: 1.0,
            y: 2.0,
            z: 3.0
        }),
        Some(WireValue::Vector {
            x: 1.0,
            y: 2.0,
            z: 3.0
        })
    );
}

#[test]
fn array_element_type_selects_the_dynamic_array_type() {
    let r = |t: Type| Type::Ref(Box::new(Type::Array(Box::new(t))));
    // element type is unwrapped through `ref array<T>`
    assert!(matches!(array_element_type(&r(Type::Int)), Some(Type::Int)));
    // each element type selects the matching schema `types` entry
    let elem = |t: Option<Type>| array_from_literals(t.as_ref(), &[]).element_type;
    assert_eq!(elem(Some(Type::Int)), "i64");
    assert_eq!(elem(Some(Type::Float)), "f64");
    assert_eq!(elem(Some(Type::Bool)), "Bool");
    assert_eq!(elem(Some(Type::String)), "Str");
    assert_eq!(elem(Some(Type::Vector)), "Vector");
    assert_eq!(elem(Some(Type::Color)), "LinearColor");
    assert_eq!(elem(Some(Type::Entity)), "weak_object");
    // unknown / missing element type falls back to the game's f64 default
    assert_eq!(elem(None), "f64");
    // initial elements are read in the element type
    assert_eq!(
        array_from_literals(Some(&Type::Float), &[Literal::Int(1), Literal::Float(2.5)]).values,
        vec![WireValue::Number(1.0), WireValue::Number(2.5)]
    );
}

/// An `any` container is the game's Any Value: `WireValue` elements (the
/// schema's `types` table lists it), each literal keeping its own kind.
#[test]
fn any_containers_store_wire_values() {
    let arr = array_from_literals(
        Some(&Type::Opaque),
        &[
            Literal::Int(1),
            Literal::String("two".into()),
            Literal::Float(3.5),
            Literal::Bool(true),
        ],
    );
    assert_eq!(arr.element_type, "WireValue");
    assert_eq!(
        arr.values,
        vec![
            WireValue::Int(1),
            WireValue::Str("two".into()),
            WireValue::Number(3.5),
            WireValue::Bool(true)
        ]
    );
    let map = map_from_type(&Type::Map(Box::new(Type::String), Box::new(Type::Opaque)));
    assert_eq!((map.key_type, map.value_type), ("Str", "WireValue"));
}

#[test]
fn only_a_set_of_an_any_var_changes_type() {
    let set = |ty: Type| GateIO {
        inputs: vec![PortSpec::new(crate::intern::intern("Value"), ty)],
        outputs: vec![],
    };
    assert!(super::components::sets_any_var(
        crate::ir::gate_class::VAR_SET,
        &set(Type::Opaque)
    ));
    assert!(!super::components::sets_any_var(
        crate::ir::gate_class::VAR_SET,
        &set(Type::Int)
    ));
    assert!(!super::components::sets_any_var(
        crate::ir::gate_class::VAR_GET,
        &set(Type::Opaque)
    ));
}

/// Gates whose hand-written data-struct entry carries the fields their
/// inlined literals land in. Each row: the gate, the struct and fields it
/// must map to, and what is lost without the entry.
#[test]
fn gate_data_structs_carry_their_literal_fields() {
    let rows: &[(&str, &str, &str, &[&str])] = &[
        // Without this entry the inlined X/Y/Z literals of
        // `Vec(1.0, 2.0, 3.0)` are dropped at emit and the vector reads
        // (0,0,0).
        (
            "MakeVector keeps its X/Y/Z literals",
            crate::ir::gate_class::MAKE_VECTOR,
            "BCSComponentVertex_Expr_MakeVector",
            &["X", "Y", "Z"],
        ),
        // Without this entry a literal `b`/tolerance arg of
        // `NearlyEqual(x, 1.0, 0.001)` drops to 0, so comparisons against
        // any non-zero constant always fail.
        (
            "NearlyEqual keeps its operand and tolerance literals",
            crate::ir::gate_class::NEARLY_EQUAL,
            "BCSComponentVertex_Expr_NearlyEqual",
            &["InputA", "InputB", "Tolerance"],
        ),
        // With an empty field list the inlined message of
        // `ShowStatusMessage(ctrl, "hi")` is dropped at emit: the gate pastes
        // with an empty internal Message and no wire.
        (
            "ShowStatusMessage keeps its message",
            crate::ir::gate_class::PLAYERSTATE_SHOW_STATUS,
            "BCSComponentVertex_Exec_PlayerState_ShowStatusMessage",
            &["Message"],
        ),
    ];
    let mut failures = Vec::new();
    for (label, gate, data_struct, fields) in rows {
        let got = data_struct_for_gate(gate);
        if got != Some((*data_struct, *fields, false)) {
            failures.push(format!("{label}: {gate} maps to {got:?}"));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} rows failed:\n{}",
        failures.len(),
        rows.len(),
        failures.join("\n")
    );
}

/// A module with nothing in it still emits a valid save: the outer chip.
#[test]
fn an_empty_module_emits_a_brz() {
    let module = crate::ir::Module::new("empty");
    let bytes = emit_brz(
        &module,
        &ProgramSettings::default(),
        &crate::layout::LayoutResult::default(),
        &EmitOptions::default(),
    )
    .expect("an empty module emits");
    assert!(
        bytes.len() > 32,
        "well over a header: {} bytes",
        bytes.len()
    );
    // A `.brz` starts with a `BRZ\0` magic, then a zstd-compressed payload.
    assert_eq!(&bytes[..4], b"BRZ\0");
}

#[test]
fn every_gate_data_field_serializes_a_literal() {
    // Exhaustive write audit: one node per derived gate class, with a
    // schema-typed literal in EVERY representable field, emitted through
    // the real brz writer. Catches any field whose inlined literal can't
    // be boxed or serialized, for every component in the game.

    let schema = brdb::schemas::bricks_components_schema_max();
    let mut builder = ModuleBuilder::new("audit");
    builder.module.scopes.insert(
        crate::ir::ROOT_SCOPE_ID,
        crate::ir::ScopeInfo {
            kind: crate::ir::ScopeKind::ModuleRoot,
            source_range: crate::diagnostic::SourceRange::default(),
            parent: None,
        },
    );
    let mut filled = 0usize;
    let mut gates = 0usize;

    for (class, (struct_name, fields)) in derived_gate_data() {
        // Special-cased emit branches with their own property contracts.
        if matches!(
            *class,
            "BrickComponentType_Var"
                | "BrickComponentType_ArrayVar"
                | "BrickComponentType_Internal_MicrochipInput"
                | "BrickComponentType_Internal_MicrochipOutput"
                | "BrickComponentType_Exec_Character_SetInventoryEntry"
        ) {
            continue;
        }
        let mut props: crate::collections::HashMap<crate::intern::Sym, Literal> =
            std::collections::HashMap::default();
        for field in fields {
            let Some(ty) = schema_field_type_str(struct_name, field) else {
                continue;
            };
            let lit = if schema.get_enum(&ty).is_some() {
                Some(Literal::Int(0))
            } else {
                match ty.as_str() {
                    "str" => Some(Literal::String("x".into())),
                    "bool" => Some(Literal::Bool(true)),
                    "i8" | "i16" | "i32" | "i64" | "u8" | "u16" | "u32" | "u64" => {
                        Some(Literal::Int(1))
                    }
                    "f32" | "f64" => Some(Literal::Float(1.5)),
                    "WireValue" => Some(Literal::Float(2.5)),
                    "Vector" => Some(Literal::Vector {
                        x: 1.0,
                        y: 2.0,
                        z: 3.0,
                    }),
                    "Rotator" => Some(Literal::Rotator {
                        pitch: 1.0,
                        yaw: 2.0,
                        roll: 3.0,
                    }),
                    "Quat" => Some(Literal::Quat {
                        x: 0.0,
                        y: 0.0,
                        z: 0.0,
                        w: 1.0,
                    }),
                    "class" | "object" => Some(Literal::Asset {
                        asset_type: "BRItemBase".into(),
                        asset_name: "base:weapons/pickaxe".into(),
                    }),
                    // arrays, composite structs, dynamic containers: not
                    // literal-representable; the writer fills defaults.
                    _ => None,
                }
            };
            if let Some(l) = lit {
                props.insert(crate::intern::intern(field), l);
                filled += 1;
            }
        }
        builder.add_gate(AddNodeOpts {
            gate_class: class,
            properties: props,
            ..Default::default()
        });
        gates += 1;
    }
    assert!(
        gates > 150,
        "sweep should cover the whole pair table, got {gates}"
    );
    assert!(filled > 200, "sweep should fill real fields, got {filled}");

    let module = builder.module;
    let lr = crate::layout::layout(&module);
    let brz = emit_brz(
        &module,
        &ProgramSettings::default(),
        &lr,
        &EmitOptions::default(),
    );
    assert!(
        brz.is_ok(),
        "every gate's data fields should serialize inlined literals: {:?}",
        brz.err()
    );
}

#[test]
fn unlisted_gates_derive_data_structs_from_pair_table() {
    // Gates without a hand-written entry derive their (struct, full field
    // list) from brdb's game-extracted pair table + the schema, so a new
    // game gate embeds literals without a table edit.
    let entry = data_struct_for_gate("BrickComponentType_Internal_CharacterZoneEvent_Entered");
    let (s, fields, uwv) = entry.expect("zone event should derive from the pair table");
    assert_eq!(s, "BrickComponentData_Internal_CharacterZoneEvent");
    assert!(
        fields.contains(&"bCollisionEnabled_Player"),
        "derived fields should be the full struct: {fields:?}"
    );
    assert!(!uwv, "derived entries rely on per-field variant detection");
}

#[test]
fn field_enum_values_lists_justification() {
    let vals = field_enum_values(
        "BrickComponentType_Exec_PlayerState_DisplayText",
        "Justification",
    )
    .expect("justify maps to an enum field");
    for expected in ["Left", "Center", "Right"] {
        assert!(
            vals.iter().any(|v| v == expected),
            "missing {expected}: {vals:?}"
        );
    }
    // Names must be bare (no `EnumType::` prefix).
    assert!(vals.iter().all(|v| !v.contains("::")), "prefixed: {vals:?}");
}

/// `try_resolve_enum` for each row's struct, field and literal: a name
/// (bare or `Enum::`-prefixed) resolves to its engine enum int, an int
/// passes through, and an unknown name or a non-enum field gives `None`.
#[test]
fn enum_fields_resolve_names_to_their_engine_ints() {
    const EASING: &str = "BCSComponentVertex_Expr_MathEasing";
    const PICKUP_ITEM: &str = "BrickComponentData_Pickup_Item";
    const BOT_SPAWN: &str = "BrickComponentData_BotSpawn";
    let name = |s: &str| Literal::String(s.into());
    let rows: Vec<(&str, &str, &str, Literal, Option<u8>)> = vec![
        (
            "a bare name",
            DISPLAY_TEXT,
            "Justification",
            name("Left"),
            Some(0),
        ),
        (
            "a prefixed name",
            DISPLAY_TEXT,
            "Justification",
            name("EBRDisplayTextJustification::Center"),
            Some(1),
        ),
        (
            "an int passes through",
            DISPLAY_TEXT,
            "Justification",
            Literal::Int(2),
            Some(2),
        ),
        (
            "an unknown name",
            DISPLAY_TEXT,
            "Justification",
            name("Nonsense"),
            None,
        ),
        (
            "a non-enum field",
            DISPLAY_TEXT,
            "FontSize",
            name("Left"),
            None,
        ),
        (
            "an easing field is f64, not an enum",
            DISPLAY_TEXT,
            "Transition",
            name("Linear"),
            None,
        ),
        (
            "a named easing function",
            EASING,
            "Function",
            name("Quad"),
            Some(2),
        ),
        (
            "another easing function",
            EASING,
            "Function",
            name("Cubic"),
            Some(3),
        ),
        (
            "a named easing direction",
            EASING,
            "Direction",
            name("InOut"),
            Some(2),
        ),
        (
            "another easing direction",
            EASING,
            "Direction",
            name("Out"),
            Some(1),
        ),
        (
            "an easing int passes through",
            EASING,
            "Function",
            Literal::Int(5),
            Some(5),
        ),
        (
            "a brick direction",
            PICKUP_ITEM,
            "PickupOffsetDirection",
            name("X_Positive"),
            Some(0),
        ),
        (
            "the last brick direction",
            PICKUP_ITEM,
            "PickupOffsetDirection",
            name("Z_Negative"),
            Some(5),
        ),
        (
            "a brick axis",
            PICKUP_ITEM,
            "PickupAnimationAxis",
            name("X"),
            Some(0),
        ),
        (
            "the last brick axis",
            PICKUP_ITEM,
            "PickupAnimationAxis",
            name("Z"),
            Some(2),
        ),
        (
            "a collision channel",
            BOT_SPAWN,
            "TeamCollisionChannel",
            name("Channel1"),
            Some(0),
        ),
        (
            "the fourth collision channel",
            BOT_SPAWN,
            "TeamCollisionChannel",
            name("Channel4"),
            Some(3),
        ),
    ];
    let mut failures = Vec::new();
    for (label, owner, field, lit, want) in &rows {
        let got = try_resolve_enum(owner, field, lit);
        if got != *want {
            failures.push(format!(
                "{label}: {owner}.{field} = {lit:?} gave {got:?}, want {want:?}"
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} rows failed:\n{}",
        failures.len(),
        rows.len(),
        failures.join("\n")
    );
}

#[test]
fn microchip_io_labels_map_synthesized_names() {
    fn node_with_label(label: &str) -> Node {
        let mut props = HashMap::default();
        props.insert(*sym::PORT_LABEL, Literal::String(label.into()));
        Node {
            id: NodeId::fresh(),
            kind: crate::ir::NodeKind::Input,
            gate_class: "BrickComponentType_Internal_MicrochipInput",
            properties: std::sync::Arc::new(props),
            ports: std::sync::Arc::new(crate::ir::GateIO::default()),
            source_range: crate::diagnostic::SourceRange::default(),
            chip_id: None,
            chain_id: None,
            scope_id: crate::ir::ROOT_SCOPE_ID,
            note: None,
        }
    }
    // Synthesized exec plumbing reads "exec"; the anonymous return "_"
    // reads "return"; user names pass through; other underscore-prefixed
    // plumbing stays unlabeled.
    let get = |l: &str| microchip_io_label(&node_with_label(l));
    assert_eq!(get("_exec_in").as_deref(), Some("exec"));
    assert_eq!(get("_exec_out").as_deref(), Some("exec"));
    assert_eq!(get("_").as_deref(), Some("return"));
    assert_eq!(get("speed").as_deref(), Some("speed"));
    assert_eq!(get("_hidden"), None);
    assert_eq!(get(""), None);
}

#[test]
fn chip_is_closed_reads_the_closed_prop() {
    let mut node = Node {
        id: NodeId::fresh(),
        kind: crate::ir::NodeKind::Chip,
        gate_class: gc::MICROCHIP,
        properties: std::sync::Arc::new(HashMap::default()),
        ports: std::sync::Arc::new(crate::ir::GateIO::default()),
        source_range: crate::diagnostic::SourceRange::default(),
        chip_id: None,
        chain_id: None,
        scope_id: crate::ir::ROOT_SCOPE_ID,
        note: None,
    };
    assert!(!chip_is_closed(&node), "default is open");
    std::sync::Arc::make_mut(&mut node.properties).insert(*sym::CHIP_CLOSED, Literal::Bool(true));
    assert!(chip_is_closed(&node));
}

#[test]
fn non_empty_map_bakes_key_and_value_types() {
    // The non-empty MapVar byte layout is otherwise only exercisable in-game
    // (a .ws test can't run one), so pin the key/value types and the baked
    // entry data for the three key flavors that reach emit.

    // Int-keyed `Map<int, int>`: `i64` keys and values. The type-derived
    // map starts empty (a fresh MapVar's at-rest state).
    let int_empty = map_from_type(&Type::Map(Box::new(Type::Int), Box::new(Type::Int)));
    assert_eq!((int_empty.key_type, int_empty.value_type), ("i64", "i64"));
    assert!(
        int_empty.entries.is_empty(),
        "type-derived map carries no entries"
    );
    let int_map = map_from_literals(
        &int_empty,
        &[
            (Literal::Int(1), Literal::Int(10)),
            (Literal::Int(2), Literal::Int(20)),
        ],
    );
    assert_eq!((int_map.key_type, int_map.value_type), ("i64", "i64"));
    assert_eq!(
        int_map.entries,
        vec![
            (WireValue::Int(1), WireValue::Int(10)),
            (WireValue::Int(2), WireValue::Int(20)),
        ]
    );

    // String-keyed `Map<string, float>`: `Str` keys and `f64` values. The
    // literal key/value bake through unchanged.
    let str_empty = map_from_type(&Type::Map(Box::new(Type::String), Box::new(Type::Float)));
    assert_eq!((str_empty.key_type, str_empty.value_type), ("Str", "f64"));
    let str_map = map_from_literals(
        &str_empty,
        &[(Literal::String("hp".into()), Literal::Float(2.5))],
    );
    assert_eq!(
        str_map.entries,
        vec![(WireValue::Str("hp".to_string()), WireValue::Number(2.5))]
    );

    // Atom keys hash (xxHash64) to an int64, so at emit they are just an int
    // literal over a `Map<int, V>`: they share the int-keyed `i64` key type
    // rather than getting a distinct one.
    let atom_empty = map_from_type(&Type::Map(Box::new(Type::Int), Box::new(Type::Bool)));
    assert_eq!(
        (atom_empty.key_type, atom_empty.value_type),
        ("i64", "Bool")
    );
    let atom_hash = 0x1234_5678_9abc_def0_i64;
    let atom_map = map_from_literals(
        &atom_empty,
        &[(Literal::Int(atom_hash), Literal::Bool(true))],
    );
    assert_eq!(
        atom_map.entries,
        vec![(WireValue::Int(atom_hash), WireValue::Bool(true))]
    );
}

/// `@layout("cube")` (via `ProgramSettings::no_gate_labels`) must drop the
/// per-gate name label and leave the gate brick itself untouched.
#[test]
fn no_gate_labels_drops_the_var_name_label_but_keeps_the_gate() {
    fn text_components(world: &brdb::World) -> usize {
        let in_grids = world.grids.iter().flat_map(|(_, bricks)| bricks.iter());
        world
            .bricks
            .iter()
            .chain(in_grids)
            .flat_map(|b| b.components.iter())
            .filter(|c| {
                c.component_type()
                    .is_some_and(|t| t.to_string() == "Component_TextDisplay")
            })
            .count()
    }

    let mut builder = ModuleBuilder::new("labelled");
    let mut properties = HashMap::default();
    properties.insert(*sym::NAME_LABEL, Literal::String("counter".into()));
    builder.add_gate(AddNodeOpts {
        gate_class: "BrickComponentType_Var",
        properties,
        ..Default::default()
    });
    let lr = crate::layout::layout(&builder.module);
    let build = |no_gate_labels: bool| {
        build_world(
            &builder.module,
            &crate::ir::ProgramSettings {
                no_gate_labels,
                ..Default::default()
            },
            &lr,
            &EmitOptions::default(),
        )
        .expect("emit must succeed")
    };

    let labelled = build(false);
    let bare = build(true);
    let (labelled_text, bare_text) = (text_components(&labelled), text_components(&bare));
    assert!(
        bare_text < labelled_text,
        "the var's name label must be dropped: {labelled_text} then {bare_text}"
    );
    let brick_count =
        |w: &brdb::World| w.bricks.len() + w.grids.iter().map(|(_, b)| b.len()).sum::<usize>();
    assert_eq!(
        brick_count(&labelled),
        brick_count(&bare),
        "dropping labels must not change how many bricks are emitted"
    );
}

#[test]
fn a_handle_target_that_is_no_node_id_fails_as_a_ref_bake() {
    let mut builder = ModuleBuilder::new("handles");
    let target = builder.add_gate(AddNodeOpts {
        gate_class: "BrickComponentType_Var",
        ..Default::default()
    });
    let mut properties = HashMap::default();
    // The low 32 bits name `target`, so a truncating cast would bake a ref to it.
    let wrapped = (1i64 << 32) + i64::from(target.0);
    properties.insert(*sym::HANDLE_TARGET, Literal::Int(wrapped));
    builder.add_gate(AddNodeOpts {
        gate_class: "BrickComponentType_Var",
        properties,
        ..Default::default()
    });
    let lr = crate::layout::layout(&builder.module);
    let Err(err) = build_world(
        &builder.module,
        &ProgramSettings::default(),
        &lr,
        &EmitOptions::default(),
    ) else {
        panic!("a target past u32 is no node");
    };
    assert!(
        matches!(&err, EmitError::RefBake(m) if m.contains("is not a node id")),
        "{err}"
    );
}

#[test]
fn build_world_rejects_an_unresolvable_wire() {
    // A module wire whose endpoint never got a brick must fail emit rather
    // than produce a valid `.brz` with a missing wire. Synthetic: it guards
    // the emit backstop itself, independent of what lowering produces.

    let mut builder = ModuleBuilder::new("drop_guard");
    // One real gate so the build proceeds normally up to the wire pass.
    builder.add_gate(AddNodeOpts {
        gate_class: "BrickComponentType_Expr_MathAdd",
        ..Default::default()
    });

    // Lay out the clean module, THEN dangle a wire onto a node that was never
    // placed, so the phantom surfaces only in emit's pass-3 resolution.
    let lr = crate::layout::layout(&builder.module);
    let phantom = crate::ir::NodeId::fresh();
    builder.module.wires.push(Wire {
        source: port_ref(phantom, "Value"),
        target: port_ref(phantom, "Value"),
    });

    // `World` isn't `Debug`, so match the Result rather than `expect_err`.
    match build_world(
        &builder.module,
        &ProgramSettings::default(),
        &lr,
        &EmitOptions::default(),
    ) {
        Ok(_) => panic!("a wire to an unplaced node must fail emit, not ship a bad save"),
        Err(EmitError::DroppedWire(_)) => {}
        Err(other) => panic!("expected DroppedWire, got {other:?}"),
    }
}

#[test]
fn a_rotation_constant_converts_to_the_quaternion_a_quat_field_stores() {
    // A rotation reaching a quaternion sink is converted by the engine on
    // the wire; baked into a `Quat` data field it has to be converted here
    // instead, by UE's own `FRotator::Quaternion()`.

    let close = |a: f64, b: f64| (a - b).abs() < 1e-9;

    // No rotation is the identity quaternion.
    assert_eq!(rotator_to_quat(0.0, 0.0, 0.0), (0.0, 0.0, 0.0, 1.0));

    // A +45 degree yaw must give the EXACT quaternion the game was probed
    // with for `RotateVector` (see `lower/fold/eval.rs::rotate_vector`,
    // whose certified case rotates Vec(1,0,0) by Quat(0, 0, 0.3826, 0.9238)
    // to X=0.707 Y=0.707). This pins the conversion to measured game
    // behavior rather than to the formula alone.
    let (x, y, z, w) = rotator_to_quat(0.0, 45.0, 0.0);
    assert!(close(x, 0.0) && close(y, 0.0), "a yaw turns about Z alone");
    assert!(close(z, 0.382_683_432_365_089_8), "z was {z}");
    assert!(close(w, 0.923_879_532_511_286_7), "w was {w}");

    // Rotating Vec(1,0,0) by a +90 degree yaw gives Vec(0,1,0): the
    // conversion's sign convention has to match the standard quaternion
    // rotation the game applies, not the mirrored one.
    let (qx, qy, qz, qw) = rotator_to_quat(0.0, 90.0, 0.0);
    let (vx, vy, vz) = (1.0f64, 0.0f64, 0.0f64);
    let (cx, cy, cz) = (qy * vz - qz * vy, qz * vx - qx * vz, qx * vy - qy * vx);
    let rotated = (
        vx + 2.0 * (qw * cx + qy * cz - qz * cy),
        vy + 2.0 * (qw * cy + qz * cx - qx * cz),
        vz + 2.0 * (qw * cz + qx * cy - qy * cx),
    );
    assert!(
        close(rotated.0, 0.0) && close(rotated.1, 1.0) && close(rotated.2, 0.0),
        "+90 yaw should send +X to +Y, got {rotated:?}"
    );

    // Angles unwind to a single turn, and a compound rotation stays a unit
    // quaternion.
    assert_eq!(
        rotator_to_quat(0.0, 405.0, 0.0),
        rotator_to_quat(0.0, 45.0, 0.0)
    );
    let (x, y, z, w) = rotator_to_quat(20.0, -50.0, 110.0);
    assert!(close((x * x + y * y + z * z + w * w).sqrt(), 1.0));

    // The reshape fires only for the one mismatch that can reach a field:
    // a rotation constant bound for a quaternion.
    let rot = Literal::Rotator {
        pitch: 0.0,
        yaw: 45.0,
        roll: 0.0,
    };
    assert!(matches!(
        reshape_literal_for_struct("Quat", &rot),
        Some(Literal::Quat { .. })
    ));
    assert!(reshape_literal_for_struct("Rotator", &rot).is_none());
    let vec = Literal::Vector {
        x: 1.0,
        y: 2.0,
        z: 3.0,
    };
    assert!(reshape_literal_for_struct("Vector", &vec).is_none());
}

/// Two distinct sources into one BRICK input port is a fan-in, whichever
/// pass drew them: bus lanes, `@side` rerouters and `@label` wires have no IR
/// wire, so the check is keyed on the brick port. The game rejects the whole
/// save at load.
#[test]
fn fan_in_is_caught_wherever_the_wire_is_drawn() {
    let port = |brick: usize, name: &'static str| brdb::WirePort {
        brick_id: brick,
        component_type: BString::Static(gc::REROUTER),
        port_name: BString::Static(name),
    };
    let into_target = |src: usize| WireConnection {
        source: port(src, "RER_Output"),
        target: port(99, "RER_Input"),
    };

    let mut ctx = empty_ctx();
    let mut world = World::new();
    assert!(ctx.add_wire(&mut world, into_target(1)).is_ok());
    // The same wire again is a duplicate, not a fan-in.
    assert!(ctx.add_wire(&mut world, into_target(1)).is_ok());
    // A second, different source is.
    let err = ctx.add_wire(&mut world, into_target(2)).unwrap_err();
    assert!(
        matches!(&err, EmitError::FanIn(m) if m.contains("driven by two sources")),
        "expected a fan-in, got {err:?}"
    );

    // A different port on the same brick is untouched. Spelled on a gate
    // with two real inputs, since a rerouter has only `RER_Input`.
    let math = |brick: usize, name: &'static str| brdb::WirePort {
        brick_id: brick,
        component_type: BString::Static("BrickComponentType_Expr_MathAdd"),
        port_name: BString::Static(name),
    };
    assert!(
        ctx.add_wire(
            &mut world,
            WireConnection {
                source: port(2, "RER_Output"),
                target: math(99, "InputB"),
            },
        )
        .is_ok()
    );
}

#[test]
fn refs_default_to_the_games_null_refs() {
    let null_brick = brdb::schema::SavedBrickRef {
        brick_index_in_chunk: u32::MAX,
        ..Default::default()
    };
    assert_eq!(
        var_type_to_wire_value(Some(&Type::Brick)),
        WireValue::BrickRef(null_brick)
    );
    for t in [
        Type::Ref(Box::new(Type::Color)),
        Type::Ref(Box::new(Type::Array(Box::new(Type::Int)))),
        Type::Array(Box::new(Type::Int)),
        Type::Map(Box::new(Type::String), Box::new(Type::Int)),
    ] {
        assert_eq!(
            var_type_to_wire_value(Some(&t)),
            WireValue::ComponentRef(brdb::schema::SavedComponentRef {
                brick: null_brick,
                component_type_index: 0,
            }),
            "{t}"
        );
    }
}

#[test]
fn ref_elements_select_the_handle_storage_types() {
    let elem = |t: Type| array_from_literals(Some(&t), &[]).element_type;
    assert_eq!(elem(Type::Ref(Box::new(Type::Color))), "component_handle");
    assert_eq!(elem(Type::Array(Box::new(Type::Int))), "component_handle");
    assert_eq!(
        elem(Type::Map(Box::new(Type::String), Box::new(Type::Int))),
        "component_handle"
    );
    assert_eq!(elem(Type::Brick), "brick_handle");
    let m = map_from_type(&Type::Map(
        Box::new(Type::String),
        Box::new(Type::Ref(Box::new(Type::Color))),
    ));
    assert_eq!((m.key_type, m.value_type), ("Str", "component_handle"));
    let m = map_from_type(&Type::Map(Box::new(Type::Int), Box::new(Type::Brick)));
    assert_eq!((m.key_type, m.value_type), ("i64", "brick_handle"));
}

/// A literal bakes as its own variant whatever the port declares: lowering
/// already made an integer literal in a `float` slot a float literal, and
/// a builtin's `float`-declared port (`clamp(n, 0, 8)` with `n: int`)
/// takes the integer as written.
#[test]
fn a_literal_bakes_as_its_own_variant() {
    let floats = crate::ir::GateIO::var_write(Type::Float);
    assert_eq!(
        literal_to_wire_value_or_default(&Literal::Int(-2), &floats, "Value"),
        WireValue::Int(-2)
    );
    assert_eq!(
        literal_to_wire_value_or_default(&Literal::Float(-2.0), &floats, "Value"),
        WireValue::Number(-2.0)
    );
    let ints = crate::ir::GateIO::var_write(Type::Int);
    assert_eq!(
        literal_to_wire_value_or_default(&Literal::Int(3), &ints, "Value"),
        WireValue::Int(3)
    );
}

/// A procedural gate (`PB_Gate_*`) is placed as a procedural brick at the
/// smallest variant showing every numbered port it uses: a queue carrying
/// five values needs the {7,5,2} brick, a function call with two arguments
/// fits the smallest. Built by hand because neither gate has a surface
/// form yet; the variant pass, layout and emit are the real ones.
#[test]
fn procedural_gates_are_sized_to_the_ports_they_use() {
    let mut b = ModuleBuilder::new("variants");
    let mut gate = |class: &'static str| {
        b.add_gate(AddNodeOpts {
            gate_class: class,
            ..Default::default()
        })
    };
    let src = gate("BrickComponentType_Expr_MathAdd");
    let sink = gate("BrickComponentType_Expr_MathAdd");
    let queue = gate(gc::QUEUE_TICKS);
    let call = gate(gc::FUNCTION_CALL);
    let mut wire = |from: crate::ir::NodeId, out: &str, to: crate::ir::NodeId, inp: &str| {
        b.module.wires.push(Wire {
            source: port_ref(from, out),
            target: port_ref(to, inp),
        });
    };
    for i in 1..=5 {
        wire(src, "Output", queue, &format!("DataIn{i}"));
    }
    wire(queue, "DataOut5", sink, "InputA");
    wire(src, "Output", call, "Input0");
    wire(src, "Output", call, "Input1");

    crate::ir::gate_variants::select_gate_variants(&mut b.module);
    let lr = crate::layout::layout(&b.module);
    let world = build_world(
        &b.module,
        &ProgramSettings::default(),
        &lr,
        &EmitOptions::default(),
    )
    .unwrap_or_else(|e| panic!("emit failed: {e:?}"));

    let placed = |class: &str| -> Vec<BrickType> {
        std::iter::once(&world.bricks)
            .chain(world.grids.iter().map(|(_, bs)| bs))
            .flatten()
            .filter(|br| {
                br.components
                    .iter()
                    .any(|c| c.component_type_ref() == Some(class))
            })
            .map(|br| br.asset.clone())
            .collect()
    };
    assert_eq!(
        placed(gc::QUEUE_TICKS),
        vec![BrickType::from(("PB_Gate_QueueTicks", (7u16, 5u16, 2u16)))]
    );
    assert_eq!(
        placed(gc::FUNCTION_CALL),
        vec![BrickType::from((
            "PB_Gate_FunctionCall",
            (5u16, 5u16, 2u16)
        ))]
    );
}
