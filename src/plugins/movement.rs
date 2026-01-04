use bevy::{prelude::*, window::PrimaryWindow};

use crate::components::{Circle, GameState, Velocity};

pub struct MovementPlugin;

impl Plugin for MovementPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (apply_velocity, screen_bounce).run_if(in_state(GameState::Playing)),
        );
    }
}

fn apply_velocity(mut query: Query<(&mut Transform, &Velocity), With<Circle>>, time: Res<Time>) {
    let delta_seconds = time.delta_secs();

    for (mut transform, velocity) in query.iter_mut() {
        transform.translation.x += velocity.0.x * delta_seconds;
        transform.translation.y += velocity.0.y * delta_seconds;
    }
}

fn screen_bounce(
    mut query: Query<(&mut Transform, &mut Velocity, &Circle), With<Circle>>,
    window_q: Single<&Window, With<PrimaryWindow>>,
) {
    let window = *window_q;
    let half_width = window.width() / 2.0;
    let half_height = window.height() / 2.0;

    for (mut transform, mut velocity, circle) in query.iter_mut() {
        let radius = circle.radius;
        let left_bound = -half_width + radius;
        let right_bound = half_width - radius;
        let bottom_bound = -half_height + radius;
        let top_bound = half_height - radius;

        if transform.translation.x < left_bound {
            transform.translation.x = left_bound;
            velocity.0.x = velocity.0.x.abs();
        } else if transform.translation.x > right_bound {
            transform.translation.x = right_bound;
            velocity.0.x = -velocity.0.x.abs();
        }

        if transform.translation.y < bottom_bound {
            transform.translation.y = bottom_bound;
            velocity.0.y = velocity.0.y.abs();
        } else if transform.translation.y > top_bound {
            transform.translation.y = top_bound;
            velocity.0.y = -velocity.0.y.abs();
        }
    }
}
