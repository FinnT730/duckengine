use bevy::prelude::*;

#[derive(Component)]
pub struct Player {
}

#[unsafe(export_name = "move_player")]
pub fn move_player(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut query: Query<&mut Transform, With<Player>>,
) {
    for mut transform in query.iter_mut() {
        let speed = 5.0;

        if keyboard_input.pressed(KeyCode::KeyW) {
            transform.translation.y += speed;
        }
        if keyboard_input.pressed(KeyCode::KeyS) {
            transform.translation.y -= speed;
        }
        if keyboard_input.pressed(KeyCode::KeyA) {
            transform.translation.x -= speed;
        }
        if keyboard_input.pressed(KeyCode::KeyD) {
            transform.translation.x += speed;
        }
    }
}