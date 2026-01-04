use bevy::prelude::*;

use crate::components::{GameConfig, GameEntity, GameState, LevelState, LevelStatus, Score};

pub struct UiPlugin;

#[derive(Component)]
struct PlayAgainButton;

#[derive(Component)]
struct MenuButton;

#[derive(Component, Clone, Copy, PartialEq)]
enum ConfigTarget {
    CircleCount,
    ExplosionRadius,
    GameSpeed,
    ManualClicks,
}

// Logic component for the +/- buttons
#[derive(Component)]
struct ConfigButton {
    target: ConfigTarget,
    amount: f32, // e.g. +1.0 or -1.0
}

// Marker for the text that displays the value
#[derive(Component)]
struct ConfigValueText(ConfigTarget);

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Menu), setup_menu)
            .add_systems(Update, menu_action.run_if(in_state(GameState::Menu)))
            .add_systems(
                Update,
                config_button_handler.run_if(in_state(GameState::Menu)),
            )
            .add_systems(
                Update,
                update_config_display.run_if(in_state(GameState::Menu)),
            )
            .add_systems(OnEnter(GameState::GameOver), setup_game_over)
            .add_systems(
                Update,
                game_over_action.run_if(in_state(GameState::GameOver)),
            );
    }
}

fn setup_menu(mut commands: Commands, config: Res<GameConfig>) {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.1, 0.1, 0.1)),
            GameEntity,
        ))
        .with_children(|parent| {
            // Title
            parent.spawn((
                Text::new("CHAIN REACTION"),
                TextFont {
                    font_size: 60.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                Node {
                    margin: UiRect::bottom(Val::Px(40.0)),
                    ..default()
                },
            ));

            // --- CONFIGURATION PANEL ---
            parent
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    margin: UiRect::bottom(Val::Px(40.0)),
                    ..default()
                })
                .with_children(|panel| {
                    // Row 1: Circle Count
                    spawn_config_row(
                        panel,
                        "Particles",
                        ConfigTarget::CircleCount,
                        config.circle_count_min as f32,
                        10.0,
                    );
                    // Row 2: Explosion Radius
                    spawn_config_row(
                        panel,
                        "Boom Size",
                        ConfigTarget::ExplosionRadius,
                        config.explosion_radius,
                        10.0,
                    );
                    // Row 3: Speed
                    spawn_config_row(
                        panel,
                        "Speed",
                        ConfigTarget::GameSpeed,
                        config.max_velocity,
                        25.0,
                    );
                    spawn_config_row(
                        panel,
                        "Shots",
                        ConfigTarget::ManualClicks,
                        config.manual_explosion_limit as f32,
                        1.0,
                    );
                });

            // Start Button
            parent
                .spawn((
                    Button,
                    Node {
                        width: Val::Px(200.0),
                        height: Val::Px(60.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.2, 0.6, 0.2)),
                ))
                .with_children(|btn| {
                    btn.spawn((
                        Text::new("START GAME"),
                        TextFont {
                            font_size: 30.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });
        });
}

fn menu_action(
    interaction_q: Query<
        (&Interaction, Option<&ConfigButton>),
        (Changed<Interaction>, With<Button>),
    >,
    mut next_state: ResMut<NextState<GameState>>,
) {
    for (interaction, config_btn) in interaction_q.iter() {
        if *interaction == Interaction::Pressed && config_btn.is_none() {
            next_state.set(GameState::Playing);
        }
    }
}

fn setup_game_over(mut commands: Commands, score: Res<Score>, level: Res<LevelState>) {
    let final_score = score.total;

    let (title_text, title_color, sub_text) = match level.status {
        LevelStatus::Victory => (
            "CLEARED!",
            Color::srgb(0.2, 0.9, 0.2),
            "Perfect Run!".to_string(),
        ),
        LevelStatus::Defeat(count) => (
            "OUT OF AMMO",
            Color::srgb(0.9, 0.2, 0.2),
            format!("Remaining: {}", count),
        ),
        _ => ("GAME OVER", Color::WHITE, "".to_string()),
    };

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            // Darker background for better contrast
            BackgroundColor(Color::srgba(0.05, 0.05, 0.05, 0.9)),
            GameEntity,
        ))
        .with_children(|parent| {
            // Main Title
            parent.spawn((
                Text::new(title_text),
                TextFont {
                    font_size: 80.0,
                    ..default()
                },
                TextColor(title_color),
            ));

            // Subtitle (Remaining Count or "Perfect")
            parent.spawn((
                Text::new(sub_text),
                TextFont {
                    font_size: 30.0,
                    ..default()
                },
                TextColor(Color::srgb(0.8, 0.8, 0.8)),
                Node {
                    margin: UiRect::top(Val::Px(10.0)),
                    ..default()
                },
            ));

            // Score Display
            parent.spawn((
                Text::new(format!("Final Score: {}", final_score)),
                TextFont {
                    font_size: 50.0,
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.9, 0.2)), // Gold
                Node {
                    margin: UiRect::all(Val::Px(30.0)),
                    ..default()
                },
            ));

            // --- BUTTONS (Keep existing button logic) ---

            // Restart Button
            parent
                .spawn((
                    Button,
                    Node {
                        width: Val::Px(250.0),
                        height: Val::Px(80.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        margin: UiRect::bottom(Val::Px(15.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.2, 0.6, 0.2)),
                    PlayAgainButton,
                ))
                .with_children(|parent| {
                    parent.spawn((
                        Text::new("PLAY AGAIN"),
                        TextFont {
                            font_size: 35.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });

            // Menu Button
            parent
                .spawn((
                    Button,
                    Node {
                        width: Val::Px(250.0),
                        height: Val::Px(60.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.4, 0.4, 0.4)),
                    MenuButton,
                ))
                .with_children(|parent| {
                    parent.spawn((
                        Text::new("MAIN MENU"),
                        TextFont {
                            font_size: 25.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });
        });
}

fn game_over_action(
    interaction_q: Query<
        (&Interaction, Option<&PlayAgainButton>, Option<&MenuButton>),
        (Changed<Interaction>, With<Button>),
    >,
    mut next_state: ResMut<NextState<GameState>>,
) {
    for (interaction, play_again, menu) in interaction_q.iter() {
        if *interaction == Interaction::Pressed {
            if play_again.is_some() {
                next_state.set(GameState::Playing);
            } else if menu.is_some() {
                next_state.set(GameState::Menu);
            }
        }
    }
}

fn config_button_handler(
    mut interaction_q: Query<(&Interaction, &ConfigButton), (Changed<Interaction>, With<Button>)>,
    mut config: ResMut<GameConfig>,
) {
    for (interaction, btn) in interaction_q.iter_mut() {
        if *interaction == Interaction::Pressed {
            match btn.target {
                ConfigTarget::CircleCount => {
                    let new_min =
                        (config.circle_count_min as f32 + btn.amount).clamp(1.0, 500000.0) as u32;
                    config.circle_count_min = new_min;
                    config.circle_count_max = new_min + 10;
                }
                ConfigTarget::ExplosionRadius => {
                    config.explosion_radius =
                        (config.explosion_radius + btn.amount).clamp(10.0, 300.0);
                }
                ConfigTarget::GameSpeed => {
                    config.max_velocity = (config.max_velocity + btn.amount).clamp(0.0, 500.0);
                }
                ConfigTarget::ManualClicks => {
                    config.manual_explosion_limit =
                        (config.manual_explosion_limit as f32 + btn.amount).clamp(1.0, 10.0) as u32;
                }
            }
        }
    }
}

fn update_config_display(
    config: Res<GameConfig>,
    mut text_q: Query<(&mut Text, &ConfigValueText)>,
) {
    if config.is_changed() {
        for (mut text, tag) in text_q.iter_mut() {
            let val = match tag.0 {
                ConfigTarget::CircleCount => config.circle_count_min as f32,
                ConfigTarget::ExplosionRadius => config.explosion_radius,
                ConfigTarget::GameSpeed => config.max_velocity,
                ConfigTarget::ManualClicks => config.manual_explosion_limit as f32,
            };
            *text = Text::new(format!("{:.0}", val));
        }
    }
}

fn spawn_config_row(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    target: ConfigTarget,
    current_value: f32,
    step: f32,
) {
    parent
        .spawn(Node {
            width: Val::Px(400.0),
            height: Val::Px(50.0),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            margin: UiRect::bottom(Val::Px(10.0)),
            ..default()
        })
        .with_children(|row| {
            // Label
            row.spawn((
                Text::new(label),
                TextFont {
                    font_size: 20.0,
                    ..default()
                },
                TextColor(Color::srgb(0.8, 0.8, 0.8)),
                Node {
                    width: Val::Px(120.0),
                    ..default()
                },
            ));

            // Decrease Button (-)
            row.spawn((
                Button,
                Node {
                    width: Val::Px(40.0),
                    height: Val::Px(40.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                ConfigButton {
                    target,
                    amount: -step,
                },
                BackgroundColor(Color::srgb(0.3, 0.3, 0.3)),
            ))
            .with_children(|btn| {
                btn.spawn((
                    Text::new("-"),
                    TextFont {
                        font_size: 30.0,
                        ..default()
                    },
                    TextColor(Color::WHITE),
                ));
            });

            // Value Display
            row.spawn((
                Text::new(format!("{:.0}", current_value)),
                TextFont {
                    font_size: 25.0,
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.8, 0.2)), // Gold color for values
                ConfigValueText(target),               // Tag for updating
            ));

            // Increase Button (+)
            row.spawn((
                Button,
                Node {
                    width: Val::Px(40.0),
                    height: Val::Px(40.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                ConfigButton {
                    target,
                    amount: step,
                },
                BackgroundColor(Color::srgb(0.3, 0.3, 0.3)),
            ))
            .with_children(|btn| {
                btn.spawn((
                    Text::new("+"),
                    TextFont {
                        font_size: 30.0,
                        ..default()
                    },
                    TextColor(Color::WHITE),
                ));
            });
        });
}
