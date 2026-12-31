use bevy::prelude::*;
use bevy::{
    input::mouse::AccumulatedMouseMotion,
    prelude::*
};

#[derive(Component)]
pub struct Player;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_player);
        app.add_systems(Update, move_player);
    }
}

fn spawn_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let player = Cuboid::new(1.0, 1.0, 1.0);

    commands.spawn((
        Player,
        Mesh3d(meshes.add(player)),
        MeshMaterial3d(materials.add(Color::srgb(0.2, 0.6, 1.0))),
        Transform::from_xyz(0.0, 0.5, 0.0),
    ));
}

fn move_player(
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut transform: Single<&mut Transform, With<Player>>,
) {
    let speed = 5.0;

    if keyboard.pressed(KeyCode::KeyW) {
        transform.translation.z -= speed * time.delta_secs();
    }
    if keyboard.pressed(KeyCode::KeyS) {
        transform.translation.z += speed * time.delta_secs()
    }
    if keyboard.pressed(KeyCode::KeyA) {
        transform.translation.x -= speed * time.delta_secs();
    }
    if keyboard.pressed(KeyCode::KeyD) {
        transform.translation.x += speed * time.delta_secs();
    }
}
