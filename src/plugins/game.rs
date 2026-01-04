use bevy::{prelude::*, window::PrimaryWindow};
use rand::Rng;

use crate::{
    components::{
        Circle as CircleComponent, GameConfig, GameEntity, GameState, LevelState, LevelStatus,
        MainCamera, Velocity,
    },
    plugins::{
        input::GameInputPlugin, movement::MovementPlugin, reaction::ReactionPlugin,
        score::ScorePlugin, ui::UiPlugin,
    },
};

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GameConfig>()
            .init_resource::<LevelState>()
            .insert_state(GameState::Menu)
            .add_plugins((
                GameInputPlugin,
                MovementPlugin,
                ScorePlugin,
                ReactionPlugin,
                UiPlugin,
            ))
            .add_systems(Startup, setup)
            .add_systems(
                OnEnter(GameState::Playing),
                (spawn_circles, reset_level_state),
            )
            .add_systems(OnExit(GameState::GameOver), cleanup_system)
            .add_systems(OnExit(GameState::Menu), cleanup_system)
            .add_systems(OnExit(GameState::Playing), cleanup_system);
    }
}

fn setup(mut commands: Commands) {
    commands.spawn((Camera2d::default(), MainCamera));
}

fn spawn_circles(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    window_q: Single<&Window, With<PrimaryWindow>>,
    config: Res<GameConfig>,
) {
    let window = *window_q;
    let mut rng = rand::rng();

    let count = rng.random_range(config.circle_count_min..=config.circle_count_max);
    let base_circle_mesh = meshes.add(bevy::prelude::Circle::new(1.0));

    for _ in 0..count {
        let radius = rng.random_range(config.circle_radius_min..=config.circle_radius_max);

        let max_x = window.width() / 2.0 - radius;
        let max_y = window.height() / 2.0 - radius;
        let x = rng.random_range(-max_x..=max_x);
        let y = rng.random_range(-max_y..=max_y);

        let hue = rng.random_range(0.0..360.0);
        let color = Color::hsla(hue, 0.7, 0.8, rng.random_range(0.3..=1.0));

        let velocity = Vec2::new(
            rng.random_range(-config.max_velocity..=config.max_velocity),
            rng.random_range(-config.max_velocity..=config.max_velocity),
        );

        commands.spawn((
            CircleComponent { radius },
            Velocity(velocity),
            Mesh2d(base_circle_mesh.clone()),
            MeshMaterial2d(materials.add(ColorMaterial::from(color))),
            Transform::from_xyz(x, y, 0.0).with_scale(Vec3::splat(radius)),
            GameEntity,
        ));
    }
}

fn reset_level_state(mut level_state: ResMut<LevelState>, config: Res<GameConfig>) {
    level_state.explosions_left = config.manual_explosion_limit;
    level_state.settle_timer.reset();
    level_state.status = LevelStatus::Playing;
}

fn cleanup_system(mut commands: Commands, query: Query<Entity, With<GameEntity>>) {
    for entity in query.iter() {
        commands.entity(entity).despawn();
    }
}
