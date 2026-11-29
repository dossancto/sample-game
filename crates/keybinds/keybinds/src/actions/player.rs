use aim_grid_gateway::actions::cell_moviments::{
    MoveLeftHandToDown, MoveLeftHandToLeft, MoveLeftHandToRight, MoveLeftHandToUp,
    MoveRightHandToDown, MoveRightHandToLeft, MoveRightHandToRight, MoveRightHandToUp,
};
use bevy::prelude::*;
use bevy_enhanced_input::prelude::*;

use interaction_gateway::actions::InteractionAction;
use items_gateway::actions::{LeftItemActivation, RightItemActivation};
use player_gateway::{Player, actions::PlayerMoveFoward};

pub(super) fn plugin(app: &mut App) {
    app.add_input_context::<Player>();
    app.add_observer(setup_player_actions);
}

fn setup_player_actions(on: On<Add, Player>, mut commands: Commands) {
    let player = on.entity;

    commands.entity(player).insert(actions!(Player[
        // (
        //     Action::<Movement>::new(),
        //     DeadZone::default(),
        //     Bindings::spawn((
        //         Cardinal::wasd_keys(),
        //         Axial::left_stick()
        //     ))
        // ),
        // (
        //     Action::<RotateCamera>::new(),
        //     Scale::splat(0.04),
        //     Bindings::spawn((
        //         Spawn(Binding::mouse_motion()),
        //         Axial::right_stick()
        //     ))
        // ),
        (
            Action::<PlayerMoveFoward>::new(),
            Hold::new(999f32).one_shot(false),
            bindings![KeyCode::ShiftLeft, KeyCode::ShiftRight ]
        ),
        (
            Action::<InteractionAction>::new(),
            Hold::new(999f32).one_shot(false),
            bindings![KeyCode::KeyE, GamepadButton::West]
        ),

        (
            Action::<MoveLeftHandToUp>::new(),
            bindings![KeyCode::KeyW ]
        ),

        (
            Action::<MoveLeftHandToDown>::new(),
            bindings![KeyCode::KeyS ]
        ),

        (
            Action::<MoveLeftHandToLeft>::new(),
            bindings![KeyCode::KeyA ]
        ),

        (
            Action::<MoveLeftHandToRight>::new(),
            bindings![KeyCode::KeyD ]
        ),

        (
            Action::<MoveRightHandToUp>::new(),
            bindings![KeyCode::KeyK ]
        ),

        (
            Action::<MoveRightHandToDown>::new(),
            bindings![KeyCode::KeyJ ]
        ),

        (
            Action::<MoveRightHandToLeft>::new(),
            bindings![KeyCode::KeyH ]
        ),

        (
            Action::<MoveRightHandToRight>::new(),
            bindings![KeyCode::KeyL ]
        ),

        (
            Action::<LeftItemActivation>::new(),
            bindings![KeyCode::KeyF ]
        ),

        (
            Action::<RightItemActivation>::new(),
            bindings![KeyCode::KeyN ]
        ),
    ]));
}
