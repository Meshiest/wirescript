//! Player and team rule calls: the `$Rule/...` reference each takes, the type
//! a rule property reads as (the value Get Player/Team Rule Property gives)
//! and the value Set Player/Team Rule Property writes.

use super::*;
use crate::analysis::assets::RULE;
use crate::catalog::calls::CallSpec;
use crate::catalog::properties::{self, Property, PropertyType, Rule};
use crate::ir::gate_class as gc;

/// `Some(names_property)` for a player or team rule gate: whether its
/// reference names a property (`$Rule/<name>/<property>`) or only a rule.
fn rule_gate(gate_class: &str) -> Option<bool> {
    match gate_class {
        gc::ADD_PLAYER_RULE
        | gc::REMOVE_PLAYER_RULE
        | gc::HAS_PLAYER_RULE
        | gc::ADD_TEAM_RULE
        | gc::REMOVE_TEAM_RULE
        | gc::HAS_TEAM_RULE => Some(false),
        gc::GET_PLAYER_RULE_PROPERTY
        | gc::SET_PLAYER_RULE_PROPERTY
        | gc::GET_TEAM_RULE_PROPERTY
        | gc::SET_TEAM_RULE_PROPERTY => Some(true),
        _ => None,
    }
}

/// Whether `gate_class` writes a rule property: Set Player or Team Rule
/// Property.
pub(crate) fn sets_rule_property(gate_class: &str) -> bool {
    matches!(
        gate_class,
        gc::SET_PLAYER_RULE_PROPERTY | gc::SET_TEAM_RULE_PROPERTY
    )
}

/// The rule a `$Rule/<name>` or `$Rule/<name>/<property>` reference names, and
/// the property when it names one. `None` for any other expression, or a
/// reference that names nothing.
pub(crate) fn rule_arg(e: &Expr) -> Option<(&'static Rule, Option<&'static Property>)> {
    let Expr::AssetRef {
        asset_type,
        asset_name,
        ..
    } = e
    else {
        return None;
    };
    if asset_type != RULE {
        return None;
    }
    let (name, property) = match asset_name.split_once('/') {
        Some((n, p)) => (n, Some(p)),
        None => (asset_name.as_str(), None),
    };
    let rule = properties::rule_by_name(name)?;
    match property {
        None => Some((rule, None)),
        Some(p) => rule.property(p).map(|p| (rule, Some(p))),
    }
}

fn rule_list() -> String {
    properties::rule_names()
        .iter()
        .map(|(n, _)| format!("`{n}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Why `$Rule/<path>` names no rule or rule property, or `None` when it does.
pub(crate) fn rule_ref_problem(path: &str) -> Option<String> {
    let (name, property) = match path.split_once('/') {
        Some((n, p)) => (n, Some(p)),
        None => (path, None),
    };
    let Some(rule) = properties::rule_by_name(name) else {
        // The same rule by its class name.
        let by_class = properties::rule(name)
            .or_else(|| properties::rule(&format!("BRGameModeTeamRule_{name}")))
            .and_then(|r| properties::rule_names().iter().find(|(_, x)| std::ptr::eq(*x, r)));
        return Some(match by_class {
            Some((n, _)) => format!("names a rule by its class; write `$Rule/{n}`"),
            None => format!("is not a rule: the rules are {}", rule_list()),
        });
    };
    let property = property?;
    if rule.property(property).is_some() {
        return None;
    }
    let name = rule_names_of(rule);
    Some(if rule.properties.is_empty() {
        format!("names a property, but the `{name}` rule has none")
    } else {
        format!(
            "is not a property of the `{name}` rule: its properties are {}",
            property_list(rule)
        )
    })
}

fn rule_names_of(rule: &Rule) -> &'static str {
    properties::rule_names()
        .iter()
        .find(|(_, r)| std::ptr::eq(*r, rule))
        .map_or("", |(n, _)| n.as_str())
}

fn property_list(rule: &Rule) -> String {
    rule.properties
        .iter()
        .map(|p| format!("`{}`", p.name))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The type a rule property reads and writes as, or why a program can't.
fn property_value_type(p: &Property) -> Result<Type, String> {
    match properties::property_type(p) {
        PropertyType::Value(t) => Ok(t),
        PropertyType::Enum(_) => Ok(Type::Int),
        PropertyType::Unsupported(why) => Err(why),
    }
}

/// The argument bound to parameter `name`: named, or by its position (a
/// method's receiver is the first positional).
fn bound<'a>(spec: &CallSpec, args: &'a [CallArg], name: &str) -> Option<&'a Expr> {
    args.named(name).or_else(|| {
        let pos = spec.params.iter().position(|p| p.name == name)?;
        args.positionals().nth(pos)
    })
}

/// The value type Get Player/Team Rule Property gives: its property's. `None`
/// for any other call, and `Any` when the reference names no readable property
/// ([`check_rule_call`] reports why).
pub(super) fn rule_property_output(spec: &CallSpec, args: &[CallArg]) -> Option<Type> {
    if !matches!(
        spec.gate_class,
        gc::GET_PLAYER_RULE_PROPERTY | gc::GET_TEAM_RULE_PROPERTY
    ) {
        return None;
    }
    Some(
        bound(spec, args, "rule")
            .and_then(rule_arg)
            .and_then(|(_, p)| p)
            .and_then(|p| property_value_type(p).ok())
            .unwrap_or(Type::Any),
    )
}

/// Check a player or team rule call: its `rule` is a constant `$Rule/<name>`
/// (a property form for the Get/Set Rule Property calls) naming a property a
/// program can read, and a Set Rule Property call's value fits it. WS110
/// otherwise; a reference that names nothing has its own WS110 from inference.
pub(super) fn check_rule_call(
    ctx: &mut TypeCheckCtx<'_>,
    spec: &CallSpec,
    args: &[CallArg],
    range: &SourceRange,
) {
    let Some(wants_property) = rule_gate(spec.gate_class) else {
        return;
    };
    let Some(arg) = bound(spec, args, "rule") else {
        return;
    };
    let form = if wants_property {
        "`$Rule/<name>/<property>`"
    } else {
        "`$Rule/<name>`"
    };
    let Expr::AssetRef {
        asset_type,
        asset_name,
        range: arg_range,
    } = arg
    else {
        ctx.emit(
            "WS110",
            format!("`{}` takes the rule as a constant {form}", spec.name),
            arg.range().clone(),
        );
        return;
    };
    if asset_type != RULE {
        ctx.emit(
            "WS110",
            format!("`{}` takes the rule as a constant {form}", spec.name),
            arg_range.clone(),
        );
        return;
    }
    let Some((rule, property)) = rule_arg(arg) else {
        return;
    };
    let name = rule_names_of(rule);
    match (wants_property, property) {
        (false, Some(_)) => ctx.emit(
            "WS110",
            format!(
                "`{}` takes a rule, not one of its properties: write `$Rule/{name}`",
                spec.name
            ),
            arg_range.clone(),
        ),
        (true, None) => ctx.emit(
            "WS110",
            if rule.properties.is_empty() {
                format!(
                    "`{}` takes a rule property, and the `{name}` rule has none",
                    spec.name
                )
            } else {
                format!(
                    "`{}` takes a rule property: write `$Rule/{name}/<property>`, one of {}",
                    spec.name,
                    property_list(rule)
                )
            },
            arg_range.clone(),
        ),
        (true, Some(p)) => match property_value_type(p) {
            Err(why) => ctx.emit(
                "WS110",
                format!("`${asset_type}/{asset_name}` is {why}"),
                arg_range.clone(),
            ),
            Ok(ty) if sets_rule_property(spec.gate_class) => {
                if let Some(value) = bound(spec, args, "value") {
                    // An enum setting takes a constant member of its enum too.
                    let member = match properties::property_type(p) {
                        PropertyType::Enum(e) => super::props::enum_member_of(&e, value),
                        _ => None,
                    };
                    if member.is_none() {
                        check_value_once(ctx, value, &ty);
                    }
                }
            }
            Ok(_) => {}
        },
        (false, None) => {}
    }
    let _ = range;
}

/// Check `value` against the property's type. The argument was already inferred
/// once against the gate's `any` port, so only the diagnostics this check adds
/// are kept.
fn check_value_once(ctx: &mut TypeCheckCtx<'_>, value: &Expr, ty: &Type) {
    let mark = ctx.diagnostics.len();
    infer::check_stored_value(ctx, value, ty);
    let added: Vec<_> = ctx.diagnostics.drain(mark..).collect();
    for d in added {
        let seen = ctx.diagnostics.iter().any(|o| {
            o.code == d.code && o.message == d.message && o.range == d.range
        });
        if !seen {
            ctx.diagnostics.push(d);
        }
    }
}
