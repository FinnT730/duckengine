use bevy::app::{App, Startup, Update};
use bevy::asset::Assets;
use bevy::color::Color;
use bevy::DefaultPlugins;
use bevy::prelude::{Camera2d, Circle, ColorMaterial, Commands, Mesh, Mesh2d, MeshMaterial2d, ResMut, Transform, Resource, Component, Res, ButtonInput, KeyCode};

use mlua::prelude::*;
use DuckEngine::{register_global_functions, register_spawn_functions, SpawnQueue, LuaComponentType};
use std::fs;

mod Common;
mod Renderer;
mod Editor;
mod Player;

#[derive(Component)]
struct CircleComponent{}

// ============================================================
// Bevy Resource to hold the Lua state and spawn queue
// ============================================================

#[derive(Resource)]
struct LuaRuntime {
    lua: Lua,
    spawn_queue: SpawnQueue,
}

impl LuaRuntime {
    /// Load and execute a Lua script from a file
    pub fn load_script(&self, path: &str) -> Result<(), mlua::Error> {
        let script = fs::read_to_string(path)
            .map_err(|e| mlua::Error::external(e))?;
        self.lua.load(&script).exec()
    }

    /// Execute a Lua code string directly
    pub fn exec(&self, code: &str) -> Result<(), mlua::Error> {
        self.lua.load(code).exec()
    }
}

// ============================================================
// Bevy Systems
// ============================================================

#[unsafe(export_name = "setup")]
fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    lua_runtime: ResMut<LuaRuntime>,
) {
    commands.spawn(Camera2d);

    // ========================================================
    // Run Vec/Table conversion demos (Rust side)
    // ========================================================
    Common::lua_utils::run_all_demos(&lua_runtime.lua);

    // ========================================================
    // Load startup script from file
    // ========================================================
    if let Err(e) = lua_runtime.load_script("scripts/startup.lua") {
        eprintln!("Failed to load startup.lua: {}", e);

        // Fallback: run inline script if file doesn't exist
        lua_runtime.exec(r#"
            print("Running fallback inline script...")
            spawn_circle(0, 0, 50, 1.0, 0.0, 0.0, "Player")
            spawn_circle(100, 100, 30, 0.0, 1.0, 0.0, "Circle")
        "#).expect("Fallback script failed");
    }

    // Process all queued spawns
    process_spawn_queue(&mut commands, &mut meshes, &mut materials, &lua_runtime.spawn_queue);
}

/// System to load runtime scripts when pressing keys
#[unsafe(export_name = "runtime_script_loader")]
fn runtime_script_loader(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    lua_runtime: Res<LuaRuntime>,
) {
    // Press R to load the runtime example script
    if keyboard_input.just_pressed(KeyCode::KeyR) {
        println!("Loading runtime script...");
        if let Err(e) = lua_runtime.load_script("scripts/runtime_example.lua") {
            eprintln!("Failed to load runtime_example.lua: {}", e);
        }
    }

    // Press V to run the vec/table examples (Lua side)
    if keyboard_input.just_pressed(KeyCode::KeyV) {
        println!("Loading vec_table_examples.lua...");
        if let Err(e) = lua_runtime.load_script("scripts/vec_table_examples.lua") {
            eprintln!("Failed to load vec_table_examples.lua: {}", e);
        }
    }

    // Press T to run inline code at runtime
    if keyboard_input.just_pressed(KeyCode::KeyT) {
        println!("Running inline runtime code...");
        lua_runtime.exec(r#"
            print("Inline runtime code executed!")
            spawn_circle(rand(-200, 200), rand(-200, 200), 25, 1.0, 0.0, 1.0, "Circle")
        "#).unwrap_or_else(|e| eprintln!("Runtime code failed: {}", e));
    }
}

#[unsafe(export_name = "process_spawn_queue")]
fn process_spawn_queue(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<ColorMaterial>>,
    spawn_queue: &SpawnQueue,
) {
    for request in spawn_queue.drain_circles() {
        let mut entity = commands.spawn((
            Mesh2d(meshes.add(Circle::new(request.radius))),
            MeshMaterial2d(materials.add(Color::srgb(request.r, request.g, request.b))),
            Transform::from_xyz(request.x, request.y, 0.0),
        ));

        // Attach component based on Lua request
        if let Some(component_type) = request.component {
            match component_type {
                LuaComponentType::Player => {
                    entity.insert(Player::Player {});
                }
                LuaComponentType::Circle => {
                    entity.insert(CircleComponent {});
                }
                // Add more component types here
            }
        }
    }
}

/// System that runs every frame to process any new spawn requests from Lua
#[unsafe(export_name = "process_lua_spawns")]
fn process_lua_spawns(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    lua_runtime: ResMut<LuaRuntime>,
) {
    process_spawn_queue(&mut commands, &mut meshes, &mut materials, &lua_runtime.spawn_queue);
}

// ============================================================
// Main
// ============================================================
#[unsafe(export_name = "duck_main")]
fn main() {
    // Create the spawn queue and Lua runtime
    let spawn_queue = SpawnQueue::new();
    let lua = Lua::new();

    // Register all Lua functions
    register_global_functions(&lua).expect("Failed to register global functions");
    register_spawn_functions(&lua, spawn_queue.clone()).expect("Failed to register spawn functions");

    let lua_runtime = LuaRuntime { lua, spawn_queue };

    App::new()
        .add_plugins(DefaultPlugins)
        .insert_resource(lua_runtime)
        .add_systems(Startup, setup)
        .add_systems(Update, (Player::move_player, process_lua_spawns, runtime_script_loader))
        .run();
}
