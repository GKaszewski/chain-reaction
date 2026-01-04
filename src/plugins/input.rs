use bevy::{prelude::*, window::PrimaryWindow};

use crate::{
    components::{GameState, MainCamera},
    events::ExplosionRequest,
};

pub struct GameInputPlugin;

impl Plugin for GameInputPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            (mouse_input, touch_input).run_if(in_state(GameState::Playing)),
        );
    }
}

fn mouse_input(
    mut commands: Commands,
    mouse: Res<ButtonInput<MouseButton>>,
    q_window: Single<&Window, With<PrimaryWindow>>,
    q_camera: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
) {
    let (camera, camera_transform) = *q_camera;

    let window = *q_window;

    if mouse.just_pressed(MouseButton::Left) {
        if let Some(world_position) = window
            .cursor_position()
            .and_then(|cursor| Some(camera.viewport_to_world(camera_transform, cursor)))
            .map(|ray_result| {
                let ray = ray_result.unwrap();
                ray.origin.truncate()
            })
        {
            commands.trigger(ExplosionRequest {
                pos: world_position,
            });
        }
    }
}

fn touch_input(
    mut commands: Commands,
    touches: Res<Touches>,
    q_camera: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
) {
    let (camera, camera_transform) = *q_camera;

    for touch in touches.iter_just_pressed() {
        let position = touch.position();

        let world_position = camera
            .viewport_to_world(camera_transform, position)
            .map(|ray| ray.origin.truncate());

        match world_position {
            Ok(pos) => {
                commands.trigger(ExplosionRequest { pos });
            }
            Err(_) => {}
        }
    }
}
