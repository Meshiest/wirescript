// Synthetic / internal
pub const LITERAL: &str = "_Literal";

/// Whether `class` is a placeholder emit inlines into its consumers instead
/// of placing: a `_Literal` value or an `_Unsupported` stand-in.
pub fn is_inline_only(class: &str) -> bool {
    class == LITERAL || class == UNSUPPORTED
}
pub const UNSUPPORTED: &str = "_Unsupported";

// Infrastructure
pub const MICROCHIP: &str = "BrickComponentType_Internal_Microchip";
pub const MICROCHIP_ALT: &str = "Component_Internal_Microchip";
pub const MICROCHIP_INPUT: &str = "BrickComponentType_Internal_MicrochipInput";
pub const MICROCHIP_OUTPUT: &str = "BrickComponentType_Internal_MicrochipOutput";
pub const REROUTER: &str = "Component_Internal_Rerouter";
pub const INPUT_SPLITTER: &str = "Component_Internal_InputSplitter";

// Callable loop microchips
pub const MICROCHIP_COUNT_FOR: &str = "Component_Internal_Microchip_CountFor";
pub const MICROCHIP_FOR_EACH_ARRAY: &str = "Component_Internal_Microchip_ForEachArray";
pub const MICROCHIP_FOR_EACH_MAP: &str = "Component_Internal_Microchip_ForEachMap";
pub const CALLABLE_ENTRY_COUNT_FOR: &str = "BrickComponentType_CallableEntry_CountFor";
pub const CALLABLE_ENTRY_FOR_EACH_ARRAY: &str = "BrickComponentType_CallableEntry_ForEachArray";
pub const CALLABLE_ENTRY_FOR_EACH_MAP: &str = "BrickComponentType_CallableEntry_ForEachMap";
pub const CALLABLE_BREAK: &str = "BrickComponentType_Exec_CallableBreak";

// Callable function microchips
pub const MICROCHIP_FUNCTION_DEFINITION: &str = "Component_Internal_Microchip_FunctionDefinition";
pub const CALLABLE_ENTRY_FUNCTION: &str = "BrickComponentType_CallableEntry_Function";
pub const FUNCTION_INPUT: &str = "BrickComponentType_FunctionInput";
pub const FUNCTION_OUTPUT: &str = "BrickComponentType_FunctionOutput";

/// True for a gate class that hosts an isolated plane (a callable loop or function shell),
/// unlike `MICROCHIP`/`MICROCHIP_ALT`, whose wall is visual only.
///
/// Answered by asking for the class's plane spec rather than by a second list: a shell this
/// accepted but that had no spec would emit as a plain microchip, a save that loads and does
/// nothing.
pub fn is_plane_shell(class: &str) -> bool {
    crate::ir::plane::plane_spec_for_class(class).is_some()
}

// Variables
pub const VAR: &str = "BrickComponentType_Var";
pub const ARRAY_VAR: &str = "BrickComponentType_ArrayVar";
pub const MAP_VAR: &str = "BrickComponentType_MapVar";
pub const MAP_GET: &str = "BrickComponentType_Exec_MapVar_Get";
pub const MAP_SET: &str = "BrickComponentType_Exec_MapVar_Set";
pub const MAP_HAS: &str = "BrickComponentType_Exec_MapVar_Has";
pub const MAP_REMOVE: &str = "BrickComponentType_Exec_MapVar_Remove";
pub const MAP_CLEAR: &str = "BrickComponentType_Exec_MapVar_Clear";
pub const MAP_COPY_FROM: &str = "BrickComponentType_Exec_MapVar_CopyFrom";
pub const MAP_GET_LENGTH: &str = "BrickComponentType_Exec_MapVar_GetLength";
pub const MAP_GET_KEYS: &str = "BrickComponentType_Exec_MapVar_GetKeys";
pub const MAP_GET_VALUES: &str = "BrickComponentType_Exec_MapVar_GetValues";
pub const BUFFER_TICKS: &str = "BrickComponentType_BufferTicks";
pub const BUFFER_SECONDS: &str = "BrickComponentType_BufferSeconds";
pub const QUEUE_TICKS: &str = "BrickComponentType_QueueTicks";
pub const QUEUE_SECONDS: &str = "BrickComponentType_QueueSeconds";
pub const VARIABLE: &str = "BrickComponentType_Internal_Variable";
pub const BUFFER: &str = "BrickComponentType_Wires_Buffer";
pub const VAR_GET: &str = "BrickComponentType_Exec_Var_Get";
pub const VAR_SET: &str = "BrickComponentType_Exec_Var_Set";
pub const VAR_INCREMENT: &str = "BrickComponentType_Exec_Var_Increment";

/// Class prefixes of the exec gates that reach a Var, `ArrayVar` or `MapVar`
/// through its ref port.
pub const EXEC_VAR_PREFIX: &str = "BrickComponentType_Exec_Var_";
pub const EXEC_ARRAY_VAR_PREFIX: &str = "BrickComponentType_Exec_ArrayVar_";
pub const EXEC_MAP_VAR_PREFIX: &str = "BrickComponentType_Exec_MapVar_";

/// Whether `class` is an exec gate that reads or writes a Var, `ArrayVar` or
/// `MapVar` through its ref port.
pub fn is_container_access(class: &str) -> bool {
    [EXEC_VAR_PREFIX, EXEC_ARRAY_VAR_PREFIX, EXEC_MAP_VAR_PREFIX]
        .iter()
        .any(|p| class.starts_with(p))
}

// Array variables
pub const ARRAY_SET_AT_INDEX: &str = "BrickComponentType_Exec_ArrayVar_SetAtIndex";
pub const ARRAY_GET: &str = "BrickComponentType_Exec_ArrayVar_Get";
pub const ARRAY_PUSH: &str = "BrickComponentType_Exec_ArrayVar_Push";
pub const ARRAY_POP: &str = "BrickComponentType_Exec_ArrayVar_Pop";
pub const ARRAY_GET_LENGTH: &str = "BrickComponentType_Exec_ArrayVar_GetLength";
pub const ARRAY_REMOVE_AT_INDEX: &str = "BrickComponentType_Exec_ArrayVar_RemoveAtIndex";
pub const ARRAY_CLEAR: &str = "BrickComponentType_Exec_ArrayVar_Clear";
pub const ARRAY_SHUFFLE: &str = "BrickComponentType_Exec_ArrayVar_Shuffle";
pub const ARRAY_INSERT: &str = "BrickComponentType_Exec_ArrayVar_Insert";
pub const ARRAY_FIND: &str = "BrickComponentType_Exec_ArrayVar_Find";
pub const ARRAY_SORT: &str = "BrickComponentType_Exec_ArrayVar_Sort";
pub const ARRAY_REVERSE: &str = "BrickComponentType_Exec_ArrayVar_Reverse";
pub const ARRAY_SUM: &str = "BrickComponentType_Exec_ArrayVar_Sum";
pub const ARRAY_MIN: &str = "BrickComponentType_Exec_ArrayVar_Min";
pub const ARRAY_MAX: &str = "BrickComponentType_Exec_ArrayVar_Max";
pub const ARRAY_AVERAGE: &str = "BrickComponentType_Exec_ArrayVar_Average";
pub const ARRAY_SWAP: &str = "BrickComponentType_Exec_ArrayVar_Swap";
pub const ARRAY_FILL: &str = "BrickComponentType_Exec_ArrayVar_Fill";
pub const ARRAY_RESIZE: &str = "BrickComponentType_Exec_ArrayVar_Resize";
pub const ARRAY_SLICE: &str = "BrickComponentType_Exec_ArrayVar_Slice";
pub const ARRAY_APPEND: &str = "BrickComponentType_Exec_ArrayVar_Append";
pub const ARRAY_COPY_FROM: &str = "BrickComponentType_Exec_ArrayVar_CopyFrom";
pub const ARRAY_JOIN: &str = "BrickComponentType_Exec_ArrayVar_Join";

// Exec flow
pub const UNION: &str = "BrickComponentType_Exec_Union";
pub const BRANCH: &str = "BrickComponentType_Exec_Branch";
pub const RANDOM: &str = "BrickComponentType_Exec_Random";

// Select / Swap
pub const SELECT: &str = "BrickComponentType_Expr_Select";
pub const SWAP: &str = "BrickComponentType_Expr_Swap";

/// The class prefix of every pure expression gate.
pub const EXPR_PREFIX: &str = "BrickComponentType_Expr_";

/// Whether `class` is a pure expression gate: its outputs follow its inputs
/// with no exec pin.
pub fn is_pure_expr(class: &str) -> bool {
    class.starts_with(EXPR_PREFIX)
}

// Logic
pub const LOGICAL_AND: &str = "BrickComponentType_Expr_LogicalAND";
pub const LOGICAL_OR: &str = "BrickComponentType_Expr_LogicalOR";
pub const LOGICAL_XOR: &str = "BrickComponentType_Expr_LogicalXOR";
pub const LOGICAL_NAND: &str = "BrickComponentType_Expr_LogicalNAND";
pub const LOGICAL_NOR: &str = "BrickComponentType_Expr_LogicalNOR";
pub const LOGICAL_NOT: &str = "BrickComponentType_Expr_LogicalNOT";
pub const BITWISE_AND: &str = "BrickComponentType_Expr_BitwiseAND";
pub const BITWISE_OR: &str = "BrickComponentType_Expr_BitwiseOR";
pub const BITWISE_XOR: &str = "BrickComponentType_Expr_BitwiseXOR";
pub const BITWISE_SHIFT_LEFT: &str = "BrickComponentType_Expr_BitwiseShiftLeft";
pub const BITWISE_SHIFT_RIGHT: &str = "BrickComponentType_Expr_BitwiseShiftRight";
pub const BITWISE_NOT: &str = "BrickComponentType_Expr_BitwiseNOT";
pub const BITWISE_NAND: &str = "BrickComponentType_Expr_BitwiseNAND";
pub const BITWISE_NOR: &str = "BrickComponentType_Expr_BitwiseNOR";
pub const BITWISE_BIT_COUNT: &str = "BrickComponentType_Expr_BitwiseBitCount";

// Compare
pub const COMPARE_EQUAL: &str = "BrickComponentType_Expr_CompareEqual";
pub const COMPARE_NOT_EQUAL: &str = "BrickComponentType_Expr_CompareNotEqual";
pub const COMPARE_LESS: &str = "BrickComponentType_Expr_CompareLess";
pub const COMPARE_LESS_OR_EQUAL: &str = "BrickComponentType_Expr_CompareLessOrEqual";
pub const COMPARE_GREATER: &str = "BrickComponentType_Expr_CompareGreater";
pub const COMPARE_GREATER_OR_EQUAL: &str = "BrickComponentType_Expr_CompareGreaterOrEqual";

/// The class prefix of the `Expr_Math*` gate family.
pub const EXPR_MATH_PREFIX: &str = "BrickComponentType_Expr_Math";

/// The class prefix of the `Expr_Logical*` gate family.
pub const EXPR_LOGICAL_PREFIX: &str = "BrickComponentType_Expr_Logical";

// Math (unary)
pub const MATH_SIN: &str = "BrickComponentType_Expr_MathSin";
pub const MATH_COS: &str = "BrickComponentType_Expr_MathCos";
pub const MATH_TAN: &str = "BrickComponentType_Expr_MathTan";
pub const MATH_ASIN: &str = "BrickComponentType_Expr_MathAsin";
pub const MATH_ACOS: &str = "BrickComponentType_Expr_MathAcos";
pub const MATH_ATAN: &str = "BrickComponentType_Expr_MathAtan";
pub const MATH_SINH: &str = "BrickComponentType_Expr_MathSinh";
pub const MATH_COSH: &str = "BrickComponentType_Expr_MathCosh";
pub const MATH_TANH: &str = "BrickComponentType_Expr_MathTanh";
pub const MATH_ASINH: &str = "BrickComponentType_Expr_MathAsinh";
pub const MATH_ACOSH: &str = "BrickComponentType_Expr_MathAcosh";
pub const MATH_ATANH: &str = "BrickComponentType_Expr_MathAtanh";
pub const MATH_EXP: &str = "BrickComponentType_Expr_MathExp";
pub const MATH_LN: &str = "BrickComponentType_Expr_MathLn";
pub const MATH_SIGN: &str = "BrickComponentType_Expr_MathSign";
pub const MATH_ABS: &str = "BrickComponentType_Expr_MathAbs";
pub const MATH_SQRT: &str = "BrickComponentType_Expr_MathSqrt";
pub const MATH_NEGATE: &str = "BrickComponentType_Expr_MathNegate";
pub const ROUND: &str = "BrickComponentType_Expr_Round";
pub const FLOOR: &str = "BrickComponentType_Expr_Floor";
pub const CEIL: &str = "BrickComponentType_Expr_Ceil";
pub const DEG2RAD: &str = "BrickComponentType_Expr_MathDegreesToRadians";
pub const RAD2DEG: &str = "BrickComponentType_Expr_MathRadiansToDegrees";

// Math (binary+)
pub const MATH_ADD: &str = "BrickComponentType_Expr_MathAdd";
pub const MATH_SUBTRACT: &str = "BrickComponentType_Expr_MathSubtract";
pub const MATH_MULTIPLY: &str = "BrickComponentType_Expr_MathMultiply";
pub const MATH_DIVIDE: &str = "BrickComponentType_Expr_MathDivide";
pub const MATH_MODULO: &str = "BrickComponentType_Expr_MathModulo";
pub const MATH_MIN: &str = "BrickComponentType_Expr_MathMin";
pub const MATH_MAX: &str = "BrickComponentType_Expr_MathMax";
pub const MATH_POW: &str = "BrickComponentType_Expr_MathPow";
pub const MATH_CLAMP: &str = "BrickComponentType_Expr_MathClamp";
pub const MATH_ATAN2: &str = "BrickComponentType_Expr_MathAtan2";
pub const MATH_LOG_BASE: &str = "BrickComponentType_Expr_MathLogBase";
pub const MATH_BLEND: &str = "BrickComponentType_Expr_MathBlend";
pub const MATH_MOD_FLOORED: &str = "BrickComponentType_Expr_MathModuloFloored";
pub const EDGE_DETECTOR: &str = "BrickComponentType_Expr_EdgeDetector";
pub const EDGE_DETECTOR_EXEC: &str = "BrickComponentType_Expr_EdgeDetectorExec";

// String ops
pub const STRING_LENGTH: &str = "BrickComponentType_Expr_String_Length";
pub const STRING_CONTAINS: &str = "BrickComponentType_Expr_String_Contains";
pub const STRING_CONCATENATE: &str = "BrickComponentType_Expr_String_Concatenate";
pub const STRING_FORMAT_TEXT: &str = "BrickComponentType_Expr_String_FormatText";
pub const STRING_STARTS_WITH: &str = "BrickComponentType_Expr_String_StartsWith";
pub const STRING_ENDS_WITH: &str = "BrickComponentType_Expr_String_EndsWith";
pub const STRING_SUBSTRING: &str = "BrickComponentType_Expr_String_Substring";
pub const STRING_REPLACE: &str = "BrickComponentType_Expr_String_Replace";
pub const STRING_FIND: &str = "BrickComponentType_Expr_String_Find";
pub const STRING_SPLIT: &str = "BrickComponentType_Expr_String_Split";
pub const STRING_TO_LOWER: &str = "BrickComponentType_Expr_String_ToLower";
pub const STRING_TO_UPPER: &str = "BrickComponentType_Expr_String_ToUpper";
pub const STRING_TRIM: &str = "BrickComponentType_Expr_String_Trim";
pub const STRING_PARSE_INT: &str = "BrickComponentType_Expr_String_ParseInt";
pub const STRING_PARSE_NUMBER: &str = "BrickComponentType_Expr_String_ParseNumber";

// Color / Vector
pub const MAKE_COLOR: &str = "BrickComponentType_Expr_MakeColor";
pub const SPLIT_COLOR: &str = "BrickComponentType_Expr_SplitColor";
pub const MAKE_VECTOR: &str = "BrickComponentType_Expr_MakeVector";
pub const SPLIT_VECTOR: &str = "BrickComponentType_Expr_SplitVector";
pub const VEC_DOT: &str = "BrickComponentType_Expr_VecDotProduct";
pub const VEC_CROSS: &str = "BrickComponentType_Expr_VecCrossProduct";
pub const VEC_NORMALIZE: &str = "BrickComponentType_Expr_VecNormalize";
pub const VEC_MAGNITUDE: &str = "BrickComponentType_Expr_VecMagnitude";
pub const VEC_MAGNITUDE_SQ: &str = "BrickComponentType_Expr_VecMagnitudeSquared";
pub const VEC_DISTANCE: &str = "BrickComponentType_Expr_VecDistance";
pub const VEC_DISTANCE_SQ: &str = "BrickComponentType_Expr_VecDistanceSquared";
pub const VEC_SCALE: &str = "BrickComponentType_Expr_VecScale";

// Rotation / quaternion
pub const MAKE_ROTATION: &str = "BrickComponentType_Expr_MakeRotation";
pub const SPLIT_ROTATION: &str = "BrickComponentType_Expr_SplitRotation";
pub const ROTATE_VECTOR: &str = "BrickComponentType_Expr_RotateVector";
pub const INVERT_ROTATION: &str = "BrickComponentType_Expr_InvertRotation";
pub const DIRECTION_TO_ROTATION: &str = "BrickComponentType_Expr_DirectionToRotation";
pub const ROTATION_TO_DIRECTION: &str = "BrickComponentType_Expr_RotationToDirection";
pub const QUAT_BETWEEN: &str = "BrickComponentType_Expr_QuatBetween";
pub const QUAT_ANGLE_BETWEEN: &str = "BrickComponentType_Expr_QuatAngleBetween";
pub const QUAT_FROM_AXIS_ANGLE: &str = "BrickComponentType_Expr_QuatFromAxisAngle";
pub const QUAT_TO_AXIS_ANGLE: &str = "BrickComponentType_Expr_QuatToAxisAngle";
pub const QUAT_SLERP: &str = "BrickComponentType_Expr_QuatSlerp";

// sRGB / hex color
pub const MAKE_COLOR_SRGB: &str = "BrickComponentType_Expr_MakeColorSRGB";
pub const SPLIT_COLOR_SRGB: &str = "BrickComponentType_Expr_SplitColorSRGB";
pub const MAKE_COLOR_HEX: &str = "BrickComponentType_Expr_MakeColorHex";
pub const COLOR_TO_HEX: &str = "BrickComponentType_Expr_ColorToHex";
pub const COLOR_BLEND: &str = "BrickComponentType_Expr_ColorBlend";

// PlayerState role check (`Exec_PlayerState_*`). The Wirescript `controller` type wires
// straight into these gates' entity-typed `PlayerState` ports.
pub const PLAYERSTATE_HAS_ROLE: &str = "BrickComponentType_Exec_PlayerState_HasRole";

// Character inventory
pub const CHARACTER_SET_INVENTORY_ENTRY: &str =
    "BrickComponentType_Exec_Character_SetInventoryEntry";
pub const CHARACTER_ADD_INVENTORY_ENTRY: &str =
    "BrickComponentType_Exec_Character_AddInventoryEntry";
pub const ADD_PLAYER_RULE: &str = "BrickComponentType_Exec_AddPlayerRule";
pub const REMOVE_PLAYER_RULE: &str = "BrickComponentType_Exec_RemovePlayerRule";
pub const HAS_PLAYER_RULE: &str = "BrickComponentType_Exec_HasPlayerRule";
pub const GET_PLAYER_RULE_PROPERTY: &str = "BrickComponentType_Exec_GetPlayerRuleProperty";
pub const SET_PLAYER_RULE_PROPERTY: &str = "BrickComponentType_Exec_SetPlayerRuleProperty";
pub const ADD_TEAM_RULE: &str = "BrickComponentType_Exec_AddTeamRule";
pub const REMOVE_TEAM_RULE: &str = "BrickComponentType_Exec_RemoveTeamRule";
pub const HAS_TEAM_RULE: &str = "BrickComponentType_Exec_HasTeamRule";
pub const GET_TEAM_RULE_PROPERTY: &str = "BrickComponentType_Exec_GetTeamRuleProperty";
pub const SET_TEAM_RULE_PROPERTY: &str = "BrickComponentType_Exec_SetTeamRuleProperty";

// Stateful exec value gates
pub const EXEC_CYCLE: &str = "BrickComponentType_Exec_Cycle";
pub const EXEC_TOGGLE: &str = "BrickComponentType_Exec_Toggle";

// Misc value / exec gates
pub const PRINT_TO_CONSOLE: &str = "BrickComponentType_Exec_PrintToConsole";
pub const DELTA_TIME: &str = "BrickComponentType_Expr_DeltaTime";
pub const SERVER_UPTIME: &str = "BrickComponentType_Expr_ServerUptime";
pub const READ_BRICK_GRID: &str = "BrickComponentType_Internal_ReadBrickGrid";
pub const NEARLY_EQUAL: &str = "BrickComponentType_Expr_NearlyEqual";
pub const DAMPEN: &str = "BrickComponentType_Dampen";
pub const TWEEN: &str = "BrickComponentType_Tween";
pub const STOPWATCH: &str = "BrickComponentType_Stopwatch";
pub const SEND_CUSTOM_EVENT: &str = "BrickComponentType_Exec_SendCustomEvent";
pub const CUSTOM_EVENT: &str = "BrickComponentType_Event_Custom";
pub const SEND_CUSTOM_EVENT_GLOBAL: &str = "BrickComponentType_Exec_SendCustomEventGlobal";
pub const CUSTOM_EVENT_GLOBAL: &str = "BrickComponentType_Event_CustomGlobal";
pub const MATH_EASING: &str = "BrickComponentType_Expr_MathEasing";
pub const GAMEMODE_FILL_FROM_PLAYERS: &str =
    "BrickComponentType_Exec_Gamemode_FillArrayFromPlayers";
pub const GAMEMODE_FILL_FROM_TEAM: &str =
    "BrickComponentType_Exec_Gamemode_FillArrayFromTeamMembers";
pub const GAMEMODE_INC_TEAM_LEADERBOARD: &str =
    "BrickComponentType_Exec_Gamemode_IncrementTeamLeaderboardValue";

// PlayerState / Character / Entity gates: each player port is the entity-typed
// `PlayerState` (a `controller` value wires straight in).
pub const PLAYERSTATE_DISPLAY_TEXT: &str = "BrickComponentType_Exec_PlayerState_DisplayText";
pub const PLAYERSTATE_SHOW_STATUS: &str = "BrickComponentType_Exec_PlayerState_ShowStatusMessage";
pub const PLAYERSTATE_GET_FROM_ENTITY: &str = "BrickComponentType_Exec_PlayerState_GetFromEntity";
pub const PLAYERSTATE_GET_USER_NAME: &str = "BrickComponentType_Exec_PlayerState_GetUserName";
pub const PLAYERSTATE_GET_USER_ID: &str = "BrickComponentType_Exec_PlayerState_GetUserId";
pub const PLAYERSTATE_GET_DISPLAY_NAME: &str = "BrickComponentType_Exec_PlayerState_GetDisplayName";
pub const PLAYERSTATE_HAS_PERMISSION: &str = "BrickComponentType_Exec_PlayerState_HasPermission";
pub const PLAYERSTATE_IS_TRUSTED: &str =
    "BrickComponentType_Exec_PlayerState_IsTrustedByBrickOwner";
pub const PLAYERSTATE_SET_CAN_RESPAWN: &str = "BrickComponentType_Exec_PlayerState_SetCanRespawn";
pub const PLAYERSTATE_FORCE_RESPAWN: &str = "BrickComponentType_Exec_PlayerState_ForceRespawn";
pub const CHARACTER_GET_FROM_CONTROLLER: &str =
    "BrickComponentType_Exec_Character_GetFromController";
pub const CHARACTER_GET_AIM: &str = "BrickComponentType_Exec_Character_GetAim";
/// Exec-form sample of the same control set the seat splitter
/// ([`INPUT_SPLITTER`]) reads continuously. Not `Character_`-prefixed in the
/// game: its operand port is `Player`, which takes a character or a
/// persistent player.
pub const EXEC_GET_INPUTS: &str = "BrickComponentType_Exec_GetInputs";
pub const CHARACTER_SHOW_HINT: &str = "BrickComponentType_Exec_Character_ShowHint";
pub const CHARACTER_GET_DAMAGE: &str = "BrickComponentType_Exec_Character_GetDamage";
pub const CHARACTER_SET_DAMAGE: &str = "BrickComponentType_Exec_Character_SetDamage";
pub const CHARACTER_INC_DAMAGE: &str = "BrickComponentType_Exec_Character_IncDamage";
pub const CHARACTER_GET_SCALE: &str = "BrickComponentType_Exec_Character_GetScale";
pub const CHARACTER_SET_SCALE: &str = "BrickComponentType_Exec_Character_SetScale";
pub const CHARACTER_SET_TEMP_PERMISSION: &str =
    "BrickComponentType_Exec_Character_SetTempPermission";
pub const ENTITY_GET_LOCATION: &str = "BrickComponentType_Exec_Entity_GetLocation";
pub const ENTITY_GET_ROTATION: &str = "BrickComponentType_Exec_Entity_GetRotation";
pub const ENTITY_GET_LOCATION_ROTATION: &str = "BrickComponentType_Exec_Entity_GetLocationRotation";
pub const ENTITY_GET_LINEAR_VELOCITY: &str = "BrickComponentType_Exec_Entity_GetLinearVelocity";
pub const ENTITY_GET_ANGULAR_VELOCITY: &str = "BrickComponentType_Exec_Entity_GetAngularVelocity";
pub const ENTITY_GET_VELOCITY: &str = "BrickComponentType_Exec_Entity_GetVelocity";
pub const ENTITY_SET_LOCATION: &str = "BrickComponentType_Exec_Entity_SetLocation";
pub const ENTITY_SET_ROTATION: &str = "BrickComponentType_Exec_Entity_SetRotation";
pub const ENTITY_SET_LOCATION_ROTATION: &str = "BrickComponentType_Exec_Entity_SetLocationRotation";
pub const ENTITY_ADD_LOCATION_ROTATION: &str = "BrickComponentType_Exec_Entity_AddLocationRotation";
pub const ENTITY_TELEPORT: &str = "BrickComponentType_Exec_Entity_Teleport";
pub const ENTITY_RELATIVE_TELEPORT: &str = "BrickComponentType_Exec_Entity_RelativeTeleport";
pub const ENTITY_SET_VELOCITY: &str = "BrickComponentType_Exec_Entity_SetVelocity";
pub const ENTITY_ADD_VELOCITY: &str = "BrickComponentType_Exec_Entity_AddVelocity";
pub const ENTITY_SET_LINEAR_VELOCITY: &str = "BrickComponentType_Exec_Entity_SetLinearVelocity";
pub const ENTITY_SET_ANGULAR_VELOCITY: &str = "BrickComponentType_Exec_Entity_SetAngularVelocity";
pub const ENTITY_SET_GRAVITY_DIRECTION: &str = "BrickComponentType_Exec_Entity_SetGravityDirection";
pub const ENTITY_SET_FROZEN: &str = "BrickComponentType_Exec_Entity_SetFrozen";
pub const ENTITY_SET_VISIBLE: &str = "BrickComponentType_Exec_Entity_SetVisible";
pub const ENTITY_SET_VISIBLE_TO: &str = "BrickComponentType_Exec_Entity_SetVisibleTo";

// Gamemode
pub const GAMEMODE_GET_TEAM_BY_NAME: &str = "BrickComponentType_Exec_Gamemode_GetTeamByName";
pub const GAMEMODE_SET_LEADERBOARD: &str = "BrickComponentType_Exec_Gamemode_SetLeaderboardValue";
pub const GAMEMODE_INC_LEADERBOARD: &str =
    "BrickComponentType_Exec_Gamemode_IncrementLeaderboardValue";
pub const GAMEMODE_GET_LEADERBOARD: &str = "BrickComponentType_Exec_Gamemode_GetLeaderboardValue";
pub const GAMEMODE_GET_TEAM: &str = "BrickComponentType_Exec_Gamemode_GetTeam";
pub const GAMEMODE_IS_BUILDER_TEAM: &str = "BrickComponentType_Expr_Gamemode_IsBuilderTeam";
pub const GAMEMODE_IS_UNAFFILIATED_TEAM: &str =
    "BrickComponentType_Expr_Gamemode_IsUnaffiliatedTeam";
pub const GAMEMODE_GET_CURRENT_ROUND: &str = "BrickComponentType_Exec_Gamemode_GetCurrentRound";
pub const GAMEMODE_GET_TEAM_NAME: &str = "BrickComponentType_Exec_Gamemode_GetTeamName";
pub const GAMEMODE_SET_TEAM: &str = "BrickComponentType_Exec_Gamemode_SetTeam";
pub const GAMEMODE_SET_TEAM_PINNED: &str = "BrickComponentType_Exec_Gamemode_SetTeamPinned";
pub const GAMEMODE_PLAYER_WINS: &str = "BrickComponentType_Exec_Gamemode_PlayerWins";
pub const GAMEMODE_TEAM_WINS: &str = "BrickComponentType_Exec_Gamemode_TeamWins";
pub const GAMEMODE_GET_TEAM_LEADERBOARD: &str =
    "BrickComponentType_Exec_Gamemode_GetTeamLeaderboardValue";
pub const GAMEMODE_SET_TEAM_LEADERBOARD: &str =
    "BrickComponentType_Exec_Gamemode_SetTeamLeaderboardValue";

// Prefab / Sweep
pub const PREFAB_SPAWNER: &str = "BrickComponentType_Exec_PrefabSpawner";
pub const EXEC_SPAWN_EXPLOSION: &str = "BrickComponentType_Exec_SpawnExplosion";
pub const EXEC_SPAWN_EXPLOSION_AT: &str = "BrickComponentType_Exec_SpawnExplosionAt";
pub const SWEEP: &str = "BrickComponentType_Exec_Sweep";

// Messaging
pub const PLAYERSTATE_SHOW_CHAT: &str = "BrickComponentType_Exec_PlayerState_ShowChatMessage";
pub const PLAYERSTATE_SHOW_MESSAGE_BOX: &str = "BrickComponentType_Exec_PlayerState_ShowMessageBox";
pub const PLAYERSTATE_SHOW_OK_CANCEL_BOX: &str =
    "BrickComponentType_Exec_PlayerState_ShowOkCancelBox";
pub const PLAYERSTATE_SHOW_YES_NO_BOX: &str = "BrickComponentType_Exec_PlayerState_ShowYesNoBox";
pub const PLAYERSTATE_SHOW_TEXT_INPUT_BOX: &str =
    "BrickComponentType_Exec_PlayerState_ShowTextInputBox";
pub const GAMEMODE_BROADCAST_CHAT: &str = "BrickComponentType_Exec_Gamemode_BroadcastChatMessage";
pub const GAMEMODE_BROADCAST_STATUS: &str =
    "BrickComponentType_Exec_Gamemode_BroadcastStatusMessage";

// Audio
pub const PLAY_AUDIO_AT: &str = "Component_WireGraph_PlayAudioAt";
pub const PLAY_GLOBAL_AUDIO: &str = "BrickComponentType_Exec_PlayGlobalAudio";
pub const PLAY_CLIENT_AUDIO: &str = "BrickComponentType_Exec_PlayClientAudio";

// Entity tags
pub const ENTITY_GET_TAG: &str = "BrickComponentType_Exec_Entity_GetTag";
pub const ENTITY_SET_TAG: &str = "BrickComponentType_Exec_Entity_SetTag";

// Entity custom properties
pub const ENTITY_SET_CUSTOM_PROPERTY: &str = "BrickComponentType_Exec_Entity_SetCustomProperty";
pub const ENTITY_GET_CUSTOM_PROPERTY: &str = "BrickComponentType_Exec_Entity_GetCustomProperty";
pub const ENTITY_REMOVE_CUSTOM_PROPERTY: &str =
    "BrickComponentType_Exec_Entity_RemoveCustomProperty";
pub const ENTITY_COPY_CUSTOM_PROPERTIES: &str =
    "BrickComponentType_Exec_Entity_CopyCustomProperties";

// Player lookup
pub const FIND_PLAYER: &str = "BrickComponentType_Exec_FindPlayer";

// Change detector
pub const CHANGE_DETECTOR: &str = "BrickComponentType_Expr_ChangeDetector";
pub const CHANGE_DETECTOR_EXEC: &str = "BrickComponentType_Expr_ChangeDetectorExec";
pub const CONVERT: &str = "BrickComponentType_Expr_Convert";
pub const GET_VALUE_TYPE: &str = "BrickComponentType_Expr_GetValueType";
pub const GET_ENVIRONMENT_PROPERTY: &str = "BrickComponentType_Exec_GetEnvironmentProperty";
pub const SET_ENVIRONMENT_PROPERTY: &str = "BrickComponentType_Exec_SetEnvironmentProperty";
pub const GET_COMPONENT: &str = "BrickComponentType_Exec_GetComponent";
pub const ADD_COMPONENT: &str = "BrickComponentType_Exec_AddComponent";
pub const REMOVE_COMPONENT: &str = "BrickComponentType_Exec_RemoveComponent";
pub const GET_COMPONENT_PROPERTY: &str = "BrickComponentType_Exec_GetComponentProperty";
pub const SET_COMPONENT_PROPERTY: &str = "BrickComponentType_Exec_SetComponentProperty";
pub const CONTAINER_CHANGE_DETECTOR: &str = "BrickComponentType_Expr_ContainerChangeDetector";
pub const EVENT_LOADED: &str = "BrickComponentType_Event_Loaded";
pub const GET_BRICK_PROPERTY: &str = "BrickComponentType_Exec_GetBrickProperty";
pub const SET_BRICK_PROPERTY: &str = "BrickComponentType_Exec_SetBrickProperty";
pub const COMPONENT_GET_BRICK: &str = "BrickComponentType_Exec_Component_GetBrick";

// Brick gates
pub const BRICK_DELETE: &str = "BrickComponentType_Exec_Brick_Delete";
pub const BRICK_GET_ASSET: &str = "BrickComponentType_Exec_Brick_GetAsset";
pub const BRICK_GET_AT_LOCAL_POSITION: &str = "BrickComponentType_Exec_Brick_GetAtLocalPosition";
pub const BRICK_GET_COMPONENTS: &str = "BrickComponentType_Exec_Brick_GetComponents";
pub const BRICK_GET_GRID: &str = "BrickComponentType_Exec_Brick_GetGrid";
pub const BRICK_GET_IN_BOX: &str = "BrickComponentType_Exec_Brick_GetInBox";
pub const BRICK_GET_LOCAL_POSITION: &str = "BrickComponentType_Exec_Brick_GetLocalPosition";
pub const BRICK_GET_LOCATION: &str = "BrickComponentType_Exec_Brick_GetLocation";
pub const BRICK_GET_LOCATION_ROTATION: &str = "BrickComponentType_Exec_Brick_GetLocationRotation";
pub const BRICK_GET_ORIENTATION: &str = "BrickComponentType_Exec_Brick_GetOrientation";
pub const BRICK_GET_OWNER: &str = "BrickComponentType_Exec_Brick_GetOwner";
pub const BRICK_GET_ROTATION: &str = "BrickComponentType_Exec_Brick_GetRotation";
pub const BRICK_GET_SIZE: &str = "BrickComponentType_Exec_Brick_GetSize";
pub const BRICK_PLACE: &str = "BrickComponentType_Exec_Brick_Place";
pub const BRICK_SET_LOCAL_POSITION: &str = "BrickComponentType_Exec_Brick_SetLocalPosition";
pub const BRICK_SET_LOCAL_POSITION_ORIENTATION: &str =
    "BrickComponentType_Exec_Brick_SetLocalPositionOrientation";
pub const BRICK_SET_ORIENTATION: &str = "BrickComponentType_Exec_Brick_SetOrientation";
pub const BRICK_SET_SIZE: &str = "BrickComponentType_Exec_Brick_SetSize";
pub const FUNCTION_CALL: &str = "BrickComponentType_FunctionCall";

// Quaternion make/split/dot
pub const MAKE_QUATERNION: &str = "BrickComponentType_Expr_MakeQuaternion";
pub const SPLIT_QUATERNION: &str = "BrickComponentType_Expr_SplitQuaternion";
pub const QUAT_DOT_PRODUCT: &str = "BrickComponentType_Expr_QuatDotProduct";

// Character inventory family
pub const CHARACTER_ADD_INVENTORY_ITEM: &str = "BrickComponentType_Exec_Character_AddInventoryItem";
pub const CHARACTER_SET_INVENTORY_ITEM: &str = "BrickComponentType_Exec_Character_SetInventoryItem";
pub const CHARACTER_ADD_INVENTORY_BRICK: &str =
    "BrickComponentType_Exec_Character_AddInventoryBrick";
pub const CHARACTER_SET_INVENTORY_BRICK: &str =
    "BrickComponentType_Exec_Character_SetInventoryBrick";
pub const CHARACTER_ADD_INVENTORY_ENTITY: &str =
    "BrickComponentType_Exec_Character_AddInventoryEntity";
pub const CHARACTER_SET_INVENTORY_ENTITY: &str =
    "BrickComponentType_Exec_Character_SetInventoryEntity";
pub const CHARACTER_ADD_INVENTORY_ITEM_ADV: &str =
    "BrickComponentType_Exec_Character_AddInventoryItemAdv";
pub const CHARACTER_SET_INVENTORY_ITEM_ADV: &str =
    "BrickComponentType_Exec_Character_SetInventoryItemAdv";

// Entity / character / zone / expr gates.
pub const ENTITY_DESTROY_SPAWNED: &str = "BrickComponentType_Exec_Entity_DestroySpawned";
pub const ENTITY_DESTROY_SPAWNED_PREFAB: &str =
    "BrickComponentType_Exec_Entity_DestroySpawnedPrefab";
pub const ENTITY_GET_VELOCITY_AT_POINT: &str = "BrickComponentType_Exec_Entity_GetVelocityAtPoint";
pub const ENTITY_GET_SPEED: &str = "BrickComponentType_Exec_Entity_GetSpeed";
pub const ENTITY_GET_TEAM: &str = "BrickComponentType_Exec_Entity_GetTeam";
pub const ENTITY_SET_TEAM: &str = "BrickComponentType_Exec_Entity_SetTeam";
pub const ENTITY_IS_FROZEN: &str = "BrickComponentType_Exec_Entity_IsFrozen";
pub const ENTITY_GET_DROP_CONTENTS: &str = "BrickComponentType_Exec_Entity_GetDropContents";
pub const CHARACTER_GET_AMMO: &str = "BrickComponentType_Exec_Character_GetAmmo";
pub const CHARACTER_GRANT_AMMO: &str = "BrickComponentType_Exec_Character_GrantAmmo";
pub const CHARACTER_SET_AMMO: &str = "BrickComponentType_Exec_Character_SetAmmo";
pub const CHARACTER_GET_INVENTORY_ENTRY: &str =
    "BrickComponentType_Exec_Character_GetInventoryEntry";
pub const EXPR_ENUM_TO_INTEGER: &str = "BrickComponentType_Expr_EnumToInteger";
pub const EXPR_INTEGER_TO_ENUM: &str = "BrickComponentType_Expr_IntegerToEnum";
pub const EXPR_BITWISE_SHR_LOGICAL: &str = "BrickComponentType_Expr_BitwiseShiftRightLogical";
pub const EXPR_REMAP: &str = "BrickComponentType_Expr_Remap";
pub const EXPR_ITEM_TO_PICKUP: &str = "BrickComponentType_Expr_ItemToPickup";
pub const STRING_CHAR_TO_CODEPOINT: &str = "BrickComponentType_Expr_String_CharacterToCodepoint";
pub const STRING_CODEPOINT_TO_CHAR: &str = "BrickComponentType_Expr_String_CodepointToCharacter";
pub const GET_UNIX_EPOCH: &str = "BrickComponentType_Expr_GetUnixEpoch";
pub const FORMAT_DATE: &str = "BrickComponentType_Expr_FormatDate";
pub const GET_OWN_TRANSFORM: &str = "BrickComponentType_Exec_GetOwnTransform";
pub const SWEEP_SIMPLE: &str = "BrickComponentType_Exec_SweepSimple";
pub const ZONE_GET_ENTITIES: &str = "BrickComponentType_Exec_Zone_GetEntities";
pub const ZONE_GET_PLAYERS: &str = "BrickComponentType_Exec_Zone_GetPlayers";
pub const ARRAY_SORT_MULTIPLE: &str = "BrickComponentType_Exec_ArrayVar_SortMultiple";
pub const EXPR_COLOR_CONVERT: &str = "BrickComponentType_Expr_ColorConvert";
pub const CHARACTER_GET_CURRENT_INVENTORY_SLOT: &str =
    "BrickComponentType_Exec_Character_GetCurrentInventorySlot";
pub const CHARACTER_GET_WEAPON_CHAMBER_AMMO: &str =
    "BrickComponentType_Exec_Character_GetWeaponChamberAmmo";
pub const CHARACTER_INC_WEAPON_CHAMBER_AMMO: &str =
    "BrickComponentType_Exec_Character_IncWeaponChamberAmmo";
pub const CHARACTER_SET_WEAPON_CHAMBER_AMMO: &str =
    "BrickComponentType_Exec_Character_SetWeaponChamberAmmo";
