use bevy::prelude::*;
use chain_reaction::plugins::game::GamePlugin;

fn main() {
    App::new().add_plugins((DefaultPlugins, GamePlugin)).run();
}
