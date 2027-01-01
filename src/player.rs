use std::f32::consts::FRAC_PI_2;

use bevy::anti_alias::fxaa::Sensitivity;
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct FirstPersonCamera;

#[derive(Component)]
pub struct CameraSensitivity(Vec2);

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (spawn_player, lock_cursor_on_startup));
        app.add_systems(Update, (look_around, move_player).chain());
        app.add_systems(Update, grab_cursor);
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
        CameraSensitivity(Vec2::new(0.003, 0.003)),
        Mesh3d(meshes.add(player)),
        MeshMaterial3d(materials.add(Color::srgb(0.2, 0.6, 1.0))),
        Transform::from_xyz(0.0, 0.5, 0.0),
        children![(
            FirstPersonCamera,
            Camera3d::default(),
            Transform::from_xyz(0.0, 0.8, 0.0)
        )],
    ));
}

fn look_around(
    mouse_motion: Res<AccumulatedMouseMotion>,
    player: Single<
        (&mut Transform, &CameraSensitivity),
        (With<Player>, Without<FirstPersonCamera>),
    >,
    mut camera: Single<&mut Transform, (With<FirstPersonCamera>, Without<Player>)>,
) {
    let delta = mouse_motion.delta;
    if delta == Vec2::ZERO {
        return;
    }

    let (mut player_transform, sensitivity) = player.into_inner();

    let (yaw, _, _) = player_transform.rotation.to_euler(EulerRot::YXZ);
    let new_yaw = yaw - delta.x * sensitivity.0.x;
    player_transform.rotation = Quat::from_rotation_y(new_yaw);

    const PITCH_LIMIT: f32 = FRAC_PI_2 - 0.01;
    let (_, pitch, _) = camera.rotation.to_euler(EulerRot::YXZ);
    let new_pitch = (pitch - delta.y * sensitivity.0.y).clamp(-PITCH_LIMIT, PITCH_LIMIT);
    camera.rotation = Quat::from_rotation_x(new_pitch);
}

fn move_player(
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut transform: Single<&mut Transform, With<Player>>,
) {
    let speed = 5.0;
    let mut local_input = Vec3::ZERO;

    if keyboard.pressed(KeyCode::KeyW) {
        // transform.translation.z -= speed * time.delta_secs();
        local_input.z -= 1.0;
    }
    if keyboard.pressed(KeyCode::KeyS) {
        // transform.translation.z += speed * time.delta_secs()
        local_input.z += 1.0
    }
    if keyboard.pressed(KeyCode::KeyA) {
        // transform.translation.x -= speed * time.delta_secs();
        local_input.x -= 1.0;
    }
    if keyboard.pressed(KeyCode::KeyD) {
        // transform.translation.x += speed * time.delta_secs();
        local_input.x += 1.0;
    }

    let local_dir = local_input.normalize_or_zero();
    if local_dir == Vec3::ZERO {
        return;
    }

    let world_dir = transform.rotation * local_dir;
    transform.translation += world_dir * speed * time.delta_secs();
}

fn grab_cursor(
    window: Single<(&mut Window, &mut CursorOptions), With<PrimaryWindow>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    let (mut window, mut cursor_options) = window.into_inner();

    if mouse_buttons.just_pressed(MouseButton::Left) {
        cursor_options.grab_mode = CursorGrabMode::Locked;
        cursor_options.visible = false;
    } else if keys.just_pressed(KeyCode::Escape) {
        cursor_options.grab_mode = CursorGrabMode::None;
        cursor_options.visible = true;
    }

    if cursor_options.grab_mode == CursorGrabMode::Locked {
        let center = Vec2::new(window.width() / 2.0, window.height() / 2.0);
        window.set_cursor_position(Some(center));
    }
}

fn lock_cursor_on_startup(mut cursor_options: Single<&mut CursorOptions, With<PrimaryWindow>>) {
    cursor_options.grab_mode = CursorGrabMode::Locked;
    cursor_options.visible = false
}
