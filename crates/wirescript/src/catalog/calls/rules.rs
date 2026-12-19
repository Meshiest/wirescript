//! Player and team rule calls: give a character or a team its own copy of one
//! of the game's team rules (Health Regeneration, Water Damage, ...), take it
//! away, ask whether one applies, and read or write one of a rule's settings
//! for that character or team.
//!
//! The rule is a constant `$Rule/<name>` reference, stored in the gate's
//! `RuleType` setting as the rule's class name; the property calls take
//! `$Rule/<name>/<property>`, which also fills the gate's `PropertyName`.
//! Typecheck checks the reference and the property's type; lowering writes both
//! settings.

use super::*;

pub(super) fn register(m: &mut HashMap<&'static str, CallSpec>) {
    let character = || CallParam::req("character", WirePort::Character, Type::Character);
    let rule = || CallParam::req("rule", WirePort::RuleType, Type::Any);

    // `char.AddPlayerRule($Rule/HealthRegeneration)`: overrides the rule the
    // gamemode gave the character's team.
    m.insert(
        "AddPlayerRule",
        character_exec(
            "AddPlayerRule",
            gc::ADD_PLAYER_RULE,
            vec![character(), rule()],
            vec![],
        ),
    );
    m.insert(
        "RemovePlayerRule",
        character_exec(
            "RemovePlayerRule",
            gc::REMOVE_PLAYER_RULE,
            vec![character(), rule()],
            vec![],
        ),
    );
    m.insert(
        "HasPlayerRule",
        character_exec(
            "HasPlayerRule",
            gc::HAS_PLAYER_RULE,
            vec![character(), rule()],
            vec![CallOutput::plain(WirePort::BHasRule, Type::Bool)],
        ),
    );
    // The value's type is the property's (typecheck's `rule_property_type`).
    m.insert(
        "GetPlayerRuleProperty",
        character_exec(
            "GetPlayerRuleProperty",
            gc::GET_PLAYER_RULE_PROPERTY,
            vec![character(), rule()],
            vec![CallOutput::plain(WirePort::Value, Type::Any)],
        ),
    );
    m.insert(
        "SetPlayerRuleProperty",
        character_exec(
            "SetPlayerRuleProperty",
            gc::SET_PLAYER_RULE_PROPERTY,
            vec![
                character(),
                rule(),
                CallParam::req("value", WirePort::Value, Type::Any),
            ],
            vec![],
        ),
    );

    // `team.AddTeamRule($Rule/HealthRegeneration)`: a temporary copy that
    // overrides the team's configured rule until the next round or a reset.
    let team = || CallParam::req("team", WirePort::Team, Type::Entity);
    let team_exec = |name, gate_class, params, outputs| CallSpec {
        name,
        gate_class,
        params,
        exec: true,
        outputs,
        receiver: Some(Type::Entity),
    };
    m.insert(
        "AddTeamRule",
        team_exec(
            "AddTeamRule",
            gc::ADD_TEAM_RULE,
            vec![team(), rule()],
            vec![],
        ),
    );
    m.insert(
        "RemoveTeamRule",
        team_exec(
            "RemoveTeamRule",
            gc::REMOVE_TEAM_RULE,
            vec![team(), rule()],
            vec![],
        ),
    );
    m.insert(
        "HasTeamRule",
        team_exec(
            "HasTeamRule",
            gc::HAS_TEAM_RULE,
            vec![team(), rule()],
            vec![CallOutput::plain(WirePort::BHasRule, Type::Bool)],
        ),
    );
    m.insert(
        "GetTeamRuleProperty",
        team_exec(
            "GetTeamRuleProperty",
            gc::GET_TEAM_RULE_PROPERTY,
            vec![team(), rule()],
            vec![CallOutput::plain(WirePort::Value, Type::Any)],
        ),
    );
    m.insert(
        "SetTeamRuleProperty",
        team_exec(
            "SetTeamRuleProperty",
            gc::SET_TEAM_RULE_PROPERTY,
            vec![
                team(),
                rule(),
                CallParam::req("value", WirePort::Value, Type::Any),
            ],
            vec![],
        ),
    );
}
