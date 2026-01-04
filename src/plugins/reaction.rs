use bevy::prelude::*;

use crate::{
    components::{
        ChainReaction, Circle as _Circle, Explosion, GameConfig, GameEntity, GameState, LevelState,
        LevelStatus, SpatialGrid,
    },
    events::{CircleDestroyedMessage, ExplosionRequest},
};

pub struct ReactionPlugin;

impl Plugin for ReactionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SpatialGrid>()
            .add_message::<CircleDestroyedMessage>()
            .add_observer(on_explosion_request)
            .add_systems(Startup, setup_grid)
            .add_systems(Update, despawn_explosions)
            .add_systems(
                Update,
                (
                    update_grid,
                    collision_detection,
                    process_chain_reactions,
                    check_level_completion,
                )
                    .run_if(in_state(GameState::Playing)),
            );
    }
}

fn setup_grid(mut grid: ResMut<SpatialGrid>, config: Res<GameConfig>) {
    grid.cell_size = config.cell_size;
}

fn update_grid(mut grid: ResMut<SpatialGrid>, query: Query<(Entity, &Transform), With<_Circle>>) {
    grid.clear();

    for (entity, transform) in query.iter() {
        let pos = transform.translation.truncate();
        let cell = grid.pos_to_cell(pos);
        grid.cells.entry(cell).or_default().push(entity);
    }
}

fn collision_detection(
    mut commands: Commands,
    grid: Res<SpatialGrid>,
    config: Res<GameConfig>,
    explosions: Query<(Entity, &GlobalTransform, &Explosion)>,
    mut circles: Query<(Entity, &GlobalTransform, &_Circle)>,
    mut messages: MessageWriter<CircleDestroyedMessage>,
) {
    for (_exp_entity, exp_transform, explosion) in explosions.iter() {
        let exp_pos = exp_transform.translation().truncate();
        let center_cell = grid.pos_to_cell(exp_pos);

        for x in -1..=1 {
            for y in -1..=1 {
                let neighbor_cell = center_cell + IVec2::new(x, y);

                if let Some(entities) = grid.cells.get(&neighbor_cell) {
                    for &circle_entity in entities {
                        if let Ok((entity, circle_transform, circle_data)) =
                            circles.get_mut(circle_entity)
                        {
                            let circle_pos = circle_transform.translation().truncate();
                            let distance = exp_pos.distance(circle_pos);

                            if distance <= (explosion.radius + circle_data.radius) {
                                messages.write(CircleDestroyedMessage { pos: circle_pos });

                                commands
                                    .entity(entity)
                                    .remove::<_Circle>()
                                    .insert(ChainReaction {
                                        delay: Timer::from_seconds(
                                            config.chain_reaction_delay,
                                            TimerMode::Once,
                                        ),
                                        next_radius: explosion.radius
                                            * config.secondary_explosion_factor,
                                    });
                            }
                        }
                    }
                }
            }
        }
    }
}

fn process_chain_reactions(
    mut commands: Commands,
    time: Res<Time>,
    config: Res<GameConfig>,
    mut query: Query<(Entity, &mut ChainReaction, &GlobalTransform)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    for (entity, mut reaction, transform) in query.iter_mut() {
        reaction.delay.tick(time.delta());

        if reaction.delay.is_finished() {
            let radius = reaction.next_radius;

            commands.spawn((
                Explosion {
                    timer: Timer::from_seconds(config.explosion_duration, TimerMode::Once),
                    radius,
                },
                Transform::from_translation(transform.translation()),
                GlobalTransform::default(),
                Mesh2d(meshes.add(Circle::new(radius))),
                MeshMaterial2d(materials.add(Color::hsla(0.0, 1.0, 0.6, 0.8))),
                GameEntity,
            ));

            commands.entity(entity).despawn();
        }
    }
}

fn on_explosion_request(
    trigger: On<ExplosionRequest>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    config: Res<GameConfig>,
    mut level_state: ResMut<LevelState>,
) {
    if level_state.explosions_left == 0 {
        return;
    }

    level_state.explosions_left -= 1;

    let pos = trigger.event().pos;
    let radius = config.explosion_radius;

    commands.spawn((
        Explosion {
            timer: Timer::from_seconds(config.explosion_duration, TimerMode::Once),
            radius,
        },
        Transform::from_xyz(pos.x, pos.y, 1.0),
        GlobalTransform::default(),
        Mesh2d(meshes.add(Circle::new(radius))),
        MeshMaterial2d(materials.add(Color::hsla(60.0, 1.0, 0.8, 0.8))),
        GameEntity,
    ));
}

fn despawn_explosions(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut Explosion)>,
) {
    for (entity, mut explosion) in query.iter_mut() {
        explosion.timer.tick(time.delta());
        if explosion.timer.is_finished() {
            commands.entity(entity).despawn();
        }
    }
}

fn check_level_completion(
    time: Res<Time>,
    mut level_state: ResMut<LevelState>,
    mut next_state: ResMut<NextState<GameState>>,
    active_explosions: Query<Entity, Or<(With<Explosion>, With<ChainReaction>)>>,
    circles: Query<&_Circle>,
) {
    let circle_count = circles.iter().count();

    if circle_count == 0 {
        level_state.status = LevelStatus::Victory;
        next_state.set(GameState::GameOver);
        return;
    }

    if level_state.explosions_left == 0 {
        if active_explosions.is_empty() {
            level_state.settle_timer.tick(time.delta());

            if level_state.settle_timer.is_finished() {
                level_state.status = LevelStatus::Defeat(circle_count);
                next_state.set(GameState::GameOver);
            }
        } else {
            level_state.settle_timer.reset();
        }
    }
}
