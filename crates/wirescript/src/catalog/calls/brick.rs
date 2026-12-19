//! Brick calls: placing, deleting, moving and resizing bricks, and reading
//! where a brick is, what it is and who owns it.
//!
//! Positions, orientations and sizes are on the brick's own grid; locations
//! and rotations are in world space. A gate that changes a brick does so only
//! if the gate's owner may build there, and otherwise continues on its
//! `Failed` exec output (`on r.Failed { ... }`) instead of `ExecOut`.

use super::*;

/// An exec call whose first param, `brick`, is the method receiver.
fn brick_exec(
    name: &'static str,
    gate_class: &'static str,
    params: Vec<CallParam>,
    outputs: Vec<CallOutput>,
) -> CallSpec {
    let mut all = vec![CallParam::req("brick", WirePort::Brick, Type::Brick)];
    all.extend(params);
    CallSpec {
        name,
        gate_class,
        params: all,
        exec: true,
        outputs,
        receiver: Some(Type::Brick),
    }
}

/// The `{ Failed: exec }` result of a gate that may refuse its change.
fn failed_only() -> Vec<CallOutput> {
    vec![CallOutput::plain(
        WirePort::Failed,
        Type::Record(vec![("Failed".into(), Type::Exec)]),
    )]
}

/// The optional grid a gate looks on; unwired, the global grid.
fn grid_param() -> CallParam {
    CallParam::opt("grid", WirePort::Grid, Type::Entity)
}

pub(super) fn register(m: &mut HashMap<&'static str, CallSpec>) {
    // Placing and deleting
    // `asset` is a brick asset: what `brick.GetBrickAsset()` gives, or an
    // inventory entry's `BrickAsset`. The gate refuses gates and microchips.
    m.insert(
        "PlaceBrick",
        CallSpec {
            name: "PlaceBrick",
            gate_class: gc::BRICK_PLACE,
            params: vec![
                CallParam::req("asset", WirePort::BrickAsset, Type::Entity),
                CallParam::req("position", WirePort::Position, Type::Vector),
                CallParam::opt("size", WirePort::Size, Type::Vector),
                CallParam::opt("orientation", WirePort::Orientation, Type::Int),
                CallParam::opt("color", WirePort::Color, Type::Color),
                CallParam::opt("material", WirePort::Material, Type::Int),
                grid_param(),
            ],
            exec: true,
            outputs: vec![CallOutput::plain(
                WirePort::Brick,
                Type::Record(vec![
                    ("Brick".into(), Type::Brick),
                    ("Failed".into(), Type::Exec),
                ]),
            )],
            receiver: None,
        },
    );
    // The brick is deleted after the current update.
    m.insert(
        "DeleteBrick",
        brick_exec("DeleteBrick", gc::BRICK_DELETE, vec![], failed_only()),
    );

    // Finding bricks
    // Others' bricks are found only if the gate's owner may detect others'
    // entities.
    m.insert(
        "GetBrickAtLocalPosition",
        CallSpec {
            name: "GetBrickAtLocalPosition",
            gate_class: gc::BRICK_GET_AT_LOCAL_POSITION,
            params: vec![
                CallParam::req("position", WirePort::Position, Type::Vector),
                grid_param(),
            ],
            exec: true,
            outputs: vec![CallOutput::plain(WirePort::Brick, Type::Brick)],
            receiver: None,
        },
    );
    // The gate takes any component reference (`Component<PointLight>` or a
    // bare `Component`).
    m.insert(
        "GetComponentBrick",
        CallSpec {
            name: "GetComponentBrick",
            gate_class: gc::COMPONENT_GET_BRICK,
            params: vec![CallParam::req(
                "component",
                WirePort::Component,
                Type::Component(String::new()),
            )],
            exec: true,
            outputs: vec![CallOutput::plain(WirePort::Brick, Type::Brick)],
            receiver: Some(Type::Component(String::new())),
        },
    );

    // Reading a brick
    m.insert(
        "GetBrickAsset",
        brick_exec(
            "GetBrickAsset",
            gc::BRICK_GET_ASSET,
            vec![],
            vec![CallOutput::plain(WirePort::BrickAsset, Type::Entity)],
        ),
    );
    // Inside a microchip, `OuterGrid` is the grid its outermost microchip
    // brick is on.
    m.insert(
        "GetBrickGrid",
        brick_exec(
            "GetBrickGrid",
            gc::BRICK_GET_GRID,
            vec![],
            vec![CallOutput::plain(
                WirePort::Grid,
                Type::Record(vec![
                    ("Grid".into(), Type::Entity),
                    ("OuterGrid".into(), Type::Entity),
                ]),
            )],
        ),
    );
    m.insert(
        "GetBrickLocalPosition",
        brick_exec(
            "GetBrickLocalPosition",
            gc::BRICK_GET_LOCAL_POSITION,
            vec![],
            vec![CallOutput::plain(WirePort::Position, Type::Vector)],
        ),
    );
    m.insert(
        "GetBrickOrientation",
        brick_exec(
            "GetBrickOrientation",
            gc::BRICK_GET_ORIENTATION,
            vec![],
            vec![CallOutput::plain(WirePort::Orientation, Type::Int)],
        ),
    );
    // World-space reads: inside a microchip, the outermost microchip brick's.
    m.insert(
        "GetBrickLocation",
        brick_exec(
            "GetBrickLocation",
            gc::BRICK_GET_LOCATION,
            vec![],
            vec![CallOutput::plain(WirePort::Location, Type::Vector)],
        ),
    );
    m.insert(
        "GetBrickRotation",
        brick_exec(
            "GetBrickRotation",
            gc::BRICK_GET_ROTATION,
            vec![],
            vec![CallOutput::plain(WirePort::Rotation, Type::Rotator)],
        ),
    );
    m.insert(
        "GetBrickLocationRotation",
        brick_exec(
            "GetBrickLocationRotation",
            gc::BRICK_GET_LOCATION_ROTATION,
            vec![],
            vec![CallOutput::plain(
                WirePort::Location,
                Type::Record(vec![
                    ("Location".into(), Type::Vector),
                    ("Rotation".into(), Type::Rotator),
                ]),
            )],
        ),
    );
    // `Size` is the brick's own size; `Extent` is the size after its
    // orientation.
    m.insert(
        "GetBrickSize",
        brick_exec(
            "GetBrickSize",
            gc::BRICK_GET_SIZE,
            vec![],
            vec![CallOutput::plain(
                WirePort::Size,
                Type::Record(vec![
                    ("Size".into(), Type::Vector),
                    ("Extent".into(), Type::Vector),
                ]),
            )],
        ),
    );
    // `Owner` is the player only while they are online; `OwnerName` is
    // always set. The gate declares `OwnerName` `any` and carries a string.
    m.insert(
        "GetBrickOwner",
        brick_exec(
            "GetBrickOwner",
            gc::BRICK_GET_OWNER,
            vec![],
            vec![CallOutput::plain(
                WirePort::Owner,
                Type::Record(vec![
                    ("Owner".into(), Type::Entity),
                    ("OwnerName".into(), Type::String),
                ]),
            )],
        ),
    );

    // Moving, turning and resizing
    m.insert(
        "SetBrickLocalPosition",
        brick_exec(
            "SetBrickLocalPosition",
            gc::BRICK_SET_LOCAL_POSITION,
            vec![CallParam::req("position", WirePort::Position, Type::Vector)],
            failed_only(),
        ),
    );
    m.insert(
        "SetBrickOrientation",
        brick_exec(
            "SetBrickOrientation",
            gc::BRICK_SET_ORIENTATION,
            vec![CallParam::req(
                "orientation",
                WirePort::Orientation,
                Type::Int,
            )],
            failed_only(),
        ),
    );
    m.insert(
        "SetBrickLocalPositionOrientation",
        brick_exec(
            "SetBrickLocalPositionOrientation",
            gc::BRICK_SET_LOCAL_POSITION_ORIENTATION,
            vec![
                CallParam::req("position", WirePort::Position, Type::Vector),
                CallParam::req("orientation", WirePort::Orientation, Type::Int),
            ],
            failed_only(),
        ),
    );
    // Procedural bricks only: resizes the brick and places it at `position`
    // on its own grid, in one step.
    m.insert(
        "SetBrickSize",
        brick_exec(
            "SetBrickSize",
            gc::BRICK_SET_SIZE,
            vec![
                CallParam::req("size", WirePort::Size, Type::Vector),
                CallParam::req("position", WirePort::Position, Type::Vector),
            ],
            failed_only(),
        ),
    );
}
