use bevy::prelude::*;

use crate::{
    components::{GameConfig, GameEntity, GameState, Score},
    events::CircleDestroyedMessage,
};

pub struct ScorePlugin;

#[derive(Component)]
struct ScoreText;

impl Plugin for ScorePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Score {
            total: 0,
            multiplier: 1,
            combo_timer: Timer::from_seconds(0.5, TimerMode::Once),
        })
        .add_systems(OnEnter(GameState::Playing), setup_ui)
        .add_systems(Update, update_ui.run_if(in_state(GameState::Playing)))
        .add_systems(
            Update,
            (award_points, manage_combo).run_if(in_state(GameState::Playing)),
        );
    }
}

fn award_points(
    mut messages: MessageReader<CircleDestroyedMessage>,
    mut score: ResMut<Score>,
    config: Res<GameConfig>,
) {
    let mut hits_this_frame = 0;
    for _msg in messages.read() {
        hits_this_frame += 1;
        score.total += config.base_score * score.multiplier;
    }

    if hits_this_frame > 0 {
        if score.multiplier < 32 {
            score.multiplier += 1;
        }
        score
            .combo_timer
            .set_duration(std::time::Duration::from_secs_f32(config.combo_window));
        score.combo_timer.reset();
    }
}

fn manage_combo(time: Res<Time>, mut score: ResMut<Score>) {
    if score.multiplier > 1 {
        score.combo_timer.tick(time.delta());

        if score.combo_timer.is_finished() {
            score.multiplier = 1;
        }
    }
}

fn setup_ui(mut commands: Commands) {
    commands.spawn((
        Text::new("Score: 0 | x1"),
        TextFont {
            font_size: 30.0,
            ..default()
        },
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            left: Val::Px(10.0),
            ..default()
        },
        ScoreText,
        GameEntity,
    ));
}

fn update_ui(score: Res<Score>, mut query: Query<&mut Text, With<ScoreText>>) {
    if score.is_changed() {
        for mut text in query.iter_mut() {
            *text = Text::new(format!("Score: {} | x{}", score.total, score.multiplier));
        }
    }
}
