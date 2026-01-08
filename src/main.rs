use std::fmt::Pointer;
use bevy::app::{App, FixedUpdate, Startup, Update};
use bevy::asset::Assets;
use bevy::color::Color;
use bevy::DefaultPlugins;
use bevy::prelude::{Camera2d, Circle, ColorMaterial, Commands, Mesh, Mesh2d, MeshMaterial2d, ResMut, Transform};
use bevy::reflect::DynamicTypePath;
use bevy::scene::SceneRoot;
use crate::Renderer::RenderCtx;

mod Common;
mod Renderer;
mod Editor;
mod Player;

fn spawnDefault(    mut commands: Commands,
                    mut meshes: ResMut<Assets<Mesh>>,
                    mut materials: ResMut<Assets<ColorMaterial>>,) {

    commands.spawn(Camera2d);

    commands.spawn((
        Mesh2d(meshes.add(Circle::new(50.0))),
        MeshMaterial2d(materials.add(Color::srgb(0.5,0.5,0.5))),
        Transform::from_xyz(
            // Distribute shapes from -X_EXTENT/2 to +X_EXTENT/2.
            0.0,
            0.0,
            0.0,
        ),
        Player::Player {}
    ));

    // let ctx = Renderer::RenderCtx {
    //     scene: bevy::scene::Scene::new(bevy::ecs::world::World::new()),
    //     // entities: Default::default(),
    // };
    // println!("{}", ctx.scene.world.entities().total_count());

    // commands.spawn(());
}


fn main() {
    println!("Hello, world!");

    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, spawnDefault)
        .add_systems(Update, Player::move_player)
        .run();

}
