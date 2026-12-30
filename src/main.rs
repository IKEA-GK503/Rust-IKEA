use bevy::{ecs::schedule::graph, prelude::*, render::render_resource::CachedPipelineState::Ok};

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
        .add_plugins(DefaultPlugins)
        .add_plugins(world::WorldPlugin)
        .run();
}
