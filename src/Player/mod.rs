use bevy::prelude::*;
use crate::CircleComponent;

#[derive(Component)]
pub struct Player {
}

#[unsafe(export_name = "move_player")]
pub fn move_player(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut query: Query<&mut Transform, (With<Player>, Without<CircleComponent>)>,
    circle_query: Query<&Transform, (With<CircleComponent>, Without<Player>)>,
) {
    for mut transform in query.iter_mut() {

        for circle_transform in circle_query.iter() {
            if transform.translation.distance(circle_transform.translation) < 60.0 {
                // Simple collision response: push player back
                let direction = (transform.translation - circle_transform.translation).normalize();
                transform.translation = circle_transform.translation + direction * 60.0;
            }
        }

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