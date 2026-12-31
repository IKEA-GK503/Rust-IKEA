use bevy::{ecs::schedule::graph, prelude::*, render::render_resource::CachedPipelineState::Ok};

mod player;
mod world;

// #[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
// pub enum GameSet {
//     World,
//     Player,
//     Enemies
// }

#[derive(Component)]
pub struct Player;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(AssetPlugin {
            meta_check: bevy::asset::AssetMetaCheck::Never,
            ..default()
        }))
        .add_plugins((world::WorldPlugin, player::PlayerPlugin))
        .run();
}
