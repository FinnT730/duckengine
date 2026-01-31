use bevy::DefaultPlugins;
use bevy::app::{App, Startup, Update};
use bevy::asset::Assets;
use bevy::color::Color;
use bevy::prelude::{
    ButtonInput, Camera2d, Circle, ColorMaterial, Commands, Component, KeyCode, Mesh, Mesh2d,
    MeshMaterial2d, Res, ResMut, Resource, Transform,
};

use DuckEngine::{
    EntityHandle, EntityQueryRegistry, LuaComponentType, SpawnCircleRequest, SpawnCubeRequest, SpawnQueue,
    register_global_functions, register_query_functions, register_spawn_functions,
};
use mlua::prelude::*;
use std::fs;

mod Common;
mod Editor;
mod Player;
mod Renderer;

// ============================================================
// Embedded Scripts (compiled into the binary)
// ============================================================

const SCRIPT_STARTUP: &str = include_str!("../scripts/startup.lua");
const SCRIPT_RUNTIME_EXAMPLE: &str = include_str!("../scripts/runtime_example.lua");
const SCRIPT_VEC_TABLE_EXAMPLES: &str = include_str!("../scripts/vec_table_examples.lua");

/// Set to true during development to load scripts from files instead of embedded.
/// Set to false for release builds to use embedded scripts.
const DEV_MODE: bool = false;

/// Set to true to save compiled Lua bytecode to files after loading scripts.
/// Bytecode files will be saved to the "bytecode/" directory.
const SAVE_BYTECODE: bool = true;

#[derive(Component)]
struct CircleComponent {}

// ============================================================
// Bevy Resource to hold the Lua state and spawn queue
// ============================================================

#[derive(Resource)]
struct LuaRuntime {
    lua: Lua,
    spawn_queue: SpawnQueue,
    query_registry: EntityQueryRegistry,
}

impl LuaRuntime {
    /// Load and execute a script.
    /// In DEV_MODE: tries to load from file first, falls back to embedded.
    /// In release: uses embedded script directly.
    pub fn run_script(&self, name: &str, embedded: &str) -> Result<(), mlua::Error> {
        let script_content = if DEV_MODE {
            // Development: try file first for hot-reloading
            let path = format!("scripts/{}", name);
            match fs::read_to_string(&path) {
                Ok(script) => {
                    println!("[DEV] Loaded {} from file", name);
                    script
                }
                Err(_) => {
                    println!("[DEV] File not found, using embedded {}", name);
                    embedded.to_string()
                }
            }
        } else {
            // Release or fallback: use embedded script
            embedded.to_string()
        };

        // Load and execute the script
        let chunk = self.lua.load(&script_content);
        chunk.exec()?;

        // Save bytecode if enabled
        if SAVE_BYTECODE {
            if let Err(e) = self.save_bytecode(name, &script_content) {
                eprintln!("Warning: Failed to save bytecode for {}: {}", name, e);
            }
        }

        Ok(())
    }

    /// Execute a Lua code string directly
    pub fn exec(&self, code: &str) -> Result<(), mlua::Error> {
        self.lua.load(code).exec()
    }

    /// Save compiled bytecode to a file
    fn save_bytecode(&self, script_name: &str, source: &str) -> Result<(), Box<dyn std::error::Error>> {
        // Create bytecode directory if it doesn't exist
        fs::create_dir_all("bytecode")?;

        // Load the script as a function and dump its bytecode
        // We wrap it in a function so we can dump it
        let wrapped_code = format!("return function()\n{}\nend", source);
        let chunk = self.lua.load(&wrapped_code);
        
        // Execute to get the function, then dump it
        let func: LuaFunction = chunk.call(())?;
        
        // Use string.dump to get the bytecode by calling it directly in Lua
        let globals = self.lua.globals();
        let string_table: LuaTable = globals.get("string")?;
        let dump: LuaFunction = string_table.get("dump")?;
        let bytecode_string: LuaString = dump.call(func)?;
        // Convert LuaString to bytes - LuaString implements AsRef<[u8]>
        let bytecode = bytecode_string.as_bytes().to_vec();

        // Save to file (change extension to .luac)
        let output_name = script_name.replace(".lua", ".luac");
        let output_path = format!("bytecode/{}", output_name);
        fs::write(&output_path, bytecode)?;
        
        println!("[BYTECODE] Saved bytecode to {}", output_path);
        Ok(())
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
    // Load startup script (embedded or from file in dev mode)
    // ========================================================
    if let Err(e) = lua_runtime.run_script("startup.lua", SCRIPT_STARTUP) {
        eprintln!("Failed to run startup.lua: {}", e);
    }

    // Process all queued spawns
    process_spawn_queue(
        &mut commands,
        &mut meshes,
        &mut materials,
        &lua_runtime.spawn_queue,
        &lua_runtime.query_registry,
    );
}

/// System to load runtime scripts when pressing keys
#[unsafe(export_name = "runtime_script_loader")]
fn runtime_script_loader(keyboard_input: Res<ButtonInput<KeyCode>>, lua_runtime: Res<LuaRuntime>) {
    // Press R to load the runtime example script
    if keyboard_input.just_pressed(KeyCode::KeyR) {
        println!("Loading runtime script...");
        if let Err(e) = lua_runtime.run_script("runtime_example.lua", SCRIPT_RUNTIME_EXAMPLE) {
            eprintln!("Failed to run runtime_example.lua: {}", e);
        }
    }

    // Press V to run the vec/table examples (Lua side)
    if keyboard_input.just_pressed(KeyCode::KeyV) {
        println!("Loading vec_table_examples.lua...");
        if let Err(e) = lua_runtime.run_script("vec_table_examples.lua", SCRIPT_VEC_TABLE_EXAMPLES)
        {
            eprintln!("Failed to run vec_table_examples.lua: {}", e);
        }
    }

    // Press T to run inline code at runtime
    if keyboard_input.just_pressed(KeyCode::KeyT) {
        println!("Running inline runtime code...");
        lua_runtime.exec(r#"
            print("Inline runtime code executed!")
            local handle = spawn_circle(rand(-200, 200), rand(-200, 200), 25, 1.0, 0.0, 1.0, "Circle")
            print("Spawned circle with handle: " .. tostring(handle))
            local cube_handle = spawn_cube(100, 100, 30, 0.0, 1.0, 0.0, {"Circle"})
            print("Spawned cube with handle: " .. tostring(cube_handle))
        "#).unwrap_or_else(|e| eprintln!("Runtime code failed: {}", e));
    }
}

#[unsafe(export_name = "process_spawn_queue")]
fn process_spawn_queue(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<ColorMaterial>>,
    spawn_queue: &SpawnQueue,
    query_registry: &EntityQueryRegistry,
) {
    for (spawn_type, request, handle) in spawn_queue.drain() {
        let entity_handle = handle.unwrap_or_else(|| spawn_queue.next_handle());
        let mut component_names = Vec::new();

        match spawn_type.as_str() {
            "spawn_circle" => {
                if let Ok(circle_req) = request.downcast::<SpawnCircleRequest>() {
                    let req = *circle_req;
                    let mut entity = commands.spawn((
                        Mesh2d(meshes.add(Circle::new(req.radius))),
                        MeshMaterial2d(materials.add(Color::srgb(req.r, req.g, req.b))),
                        Transform::from_xyz(req.x, req.y, 0.0),
                    ));

                    // Attach components based on Lua request
                    for component_name in &req.components {
                        component_names.push(component_name.clone());
                        match component_name.as_str() {
                            "Player" => {
                                entity.insert(Player::Player {});
                            }
                            "Circle" => {
                                entity.insert(CircleComponent {});
                            }
                            _ => {
                                eprintln!("Unknown component type: {}", component_name);
                            }
                        }
                    }
                }
            }
            "spawn_cube" => {
                if let Ok(cube_req) = request.downcast::<SpawnCubeRequest>() {
                    let req = *cube_req;
                    // Note: Bevy doesn't have a built-in Cube mesh for 2D, so we'll use a rectangle
                    // You might want to create a proper cube mesh or use a different shape
                    use bevy::prelude::Rectangle;
                    let mut entity = commands.spawn((
                        Mesh2d(meshes.add(Rectangle::new(req.size, req.size))),
                        MeshMaterial2d(materials.add(Color::srgb(req.r, req.g, req.b))),
                        Transform::from_xyz(req.x, req.y, 0.0),
                    ));

                    // Attach components based on Lua request
                    for component_name in &req.components {
                        component_names.push(component_name.clone());
                        match component_name.as_str() {
                            "Player" => {
                                entity.insert(Player::Player {});
                            }
                            "Circle" => {
                                entity.insert(CircleComponent {});
                            }
                            _ => {
                                eprintln!("Unknown component type: {}", component_name);
                            }
                        }
                    }
                }
            }
            _ => {
                eprintln!("Unknown spawn type: {}", spawn_type);
            }
        }

        // Register the entity in the query registry
        if !component_names.is_empty() {
            query_registry.register_entity(entity_handle, component_names);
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
    process_spawn_queue(
        &mut commands,
        &mut meshes,
        &mut materials,
        &lua_runtime.spawn_queue,
        &lua_runtime.query_registry,
    );
}

// ============================================================
// Main
// ============================================================
#[unsafe(export_name = "duck_main")]
fn main() {
    // Create the spawn queue, query registry, and Lua runtime
    let spawn_queue = SpawnQueue::new();
    let query_registry = EntityQueryRegistry::new();
    let lua = Lua::new();

    // Register all Lua functions
    register_global_functions(&lua).expect("Failed to register global functions");
    register_spawn_functions(&lua, spawn_queue.clone())
        .expect("Failed to register spawn functions");
    register_query_functions(&lua, query_registry.clone())
        .expect("Failed to register query functions");

    let lua_runtime = LuaRuntime {
        lua,
        spawn_queue,
        query_registry,
    };

    App::new()
        .add_plugins(DefaultPlugins)
        .insert_resource(lua_runtime)
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                Player::move_player,
                process_lua_spawns,
                runtime_script_loader,
            ),
        )
        .run();

    let op: Option<i32> = Some(42);
}
