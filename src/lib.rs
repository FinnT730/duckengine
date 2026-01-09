use mlua::prelude::*;
use std::sync::{Arc, Mutex};

/// Macro to define global Lua functions.
/// Usage: register_globals!(lua, "lua_name" => rust_fn, "another_name" => another_fn, ...)
#[macro_export]
macro_rules! register_globals {
    ($lua:expr, $($name:expr => $func:expr),* $(,)?) => {{
        let globals = $lua.globals();
        $(
            globals.set($name, $lua.create_function($func)?)?;
        )*
        Ok::<(), mlua::Error>(())
    }};
}

// ============================================================
// Spawn Queue - Bridge between Lua and Bevy
// ============================================================

/// Component types that can be attached via Lua
#[derive(Debug, Clone)]
pub enum LuaComponentType {
    Player,
    Circle
    // Add more component types here as needed
    // Enemy,
    // Collectible,
    // etc.
}

/// A spawn request from Lua
#[derive(Debug, Clone)]
pub struct SpawnCircleRequest {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub component: Option<LuaComponentType>,
}

#[derive(Debug, Clone)]
pub struct CubeCircleRequest {
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub component: Option<LuaComponentType>,
}

/// Thread-safe queue for spawn requests
#[derive(Default, Clone)]
pub struct SpawnQueue {
    pub circles: Arc<Mutex<Vec<SpawnCircleRequest>>>,
}

impl SpawnQueue {
    pub fn new() -> Self {
        Self {
            circles: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub fn push_circle(&self, request: SpawnCircleRequest) {
        self.circles.lock().unwrap().push(request);
    }

    pub fn drain_circles(&self) -> Vec<SpawnCircleRequest> {
        let mut queue = self.circles.lock().unwrap();
        std::mem::take(&mut *queue)
    }
}

// ============================================================
// Define your global functions here
// ============================================================

pub fn hello(_: &Lua, name: String) -> LuaResult<()> {
    println!("hello, {}!", name);
    Ok(())
}

pub fn greet(_: &Lua, name: String) -> LuaResult<String> {
    Ok(format!("Greetings, {}!", name))
}

pub fn add(_: &Lua, (a, b): (i32, i32)) -> LuaResult<i32> {
    Ok(a + b)
}

pub fn random_number(_: &Lua, (lower, upper): (i32, i32)) -> LuaResult<i32> {
    use rand::Rng;
    let mut rng = rand::thread_rng();
    Ok(rng.gen_range(lower..upper))
}
pub fn random_number_(_: &Lua) -> LuaResult<i32> {
    use rand::Rng;
    let mut rng = rand::thread_rng();
    Ok(rng.gen_range(0..100))
}

// Rust Vec of any kind of type to Lua table
#[unsafe(export_name = "vec_to_lua_table")]
// Public, non-generic wrapper with default type i32 for easy registration.
pub fn vec_to_lua_table(lua: &Lua, vec: Vec<i32>) -> LuaResult<LuaTable> {
    vec_to_lua_table_generic::<i32>(lua, vec)
}

// Generic implementation accepting any T that can be converted to Lua values.
pub fn vec_to_lua_table_generic<T>(lua: &Lua, vec: Vec<T>) -> LuaResult<LuaTable>
where
    T: IntoLua + Clone + Send + Sync + 'static,
{
    let table = lua.create_table()?;
    for (i, item) in vec.into_iter().enumerate() {
        table.set(i + 1, item)?;
    }
    Ok(table)
}

// lua Table to Rust Vec of any kind of type (generic, for internal use)
fn lua_table_to_vec<T: 'static + Send + Sync + Clone + mlua::FromLua>(_lua: &Lua, table: LuaTable) -> LuaResult<Vec<T>> {
    let mut vec = Vec::new();
    for pair in table.pairs::<LuaValue, T>() {
        let (_, value) = pair?;
        vec.push(value);
    }
    Ok(vec)
}

// Concrete wrapper for i32 tables (for Lua registration)
pub fn lua_table_to_vec_i32(_lua: &Lua, table: LuaTable) -> LuaResult<Vec<i32>> {
    lua_table_to_vec::<i32>(_lua, table)
}

// Concrete wrapper for f64 tables
pub fn lua_table_to_vec_f64(_lua: &Lua, table: LuaTable) -> LuaResult<Vec<f64>> {
    lua_table_to_vec::<f64>(_lua, table)
}

// Concrete wrapper for String tables
pub fn lua_table_to_vec_string(_lua: &Lua, table: LuaTable) -> LuaResult<Vec<String>> {
    lua_table_to_vec::<String>(_lua, table)
}

// ============================================================
// Register all global functions with a single call
// ============================================================

/// Registers all global functions into the Lua state.
/// Call this once after creating your Lua instance.
#[unsafe(export_name = "register_global_functions")]
pub fn register_global_functions(lua: &Lua) -> LuaResult<()> {
    register_globals!(lua,
        "hello" => hello,
        "greet" => greet,
        "add" => add,
        "rand" => random_number,
        "fromVec" => vec_to_lua_table,
        "toVecInt" => lua_table_to_vec_i32,
        "toVecFloat" => lua_table_to_vec_f64,
        "toVecString" => lua_table_to_vec_string,
    )?;
    Ok(())
}

/// Registers spawn functions that use the provided SpawnQueue.
/// This allows Lua to queue entity spawns that Bevy will process.
#[unsafe(export_name = "register_spawn_functions")]
pub fn register_spawn_functions(lua: &Lua, spawn_queue: SpawnQueue) -> LuaResult<()> {
    let queue = spawn_queue.clone();

    // spawn_circle(x, y, radius, r, g, b, component_name?)
    // Example: spawn_circle(100, 200, 50, 1.0, 0.0, 0.0, "Player")
    let spawn_circle = lua.create_function(move |_, args: LuaMultiValue| {
        let args_vec: Vec<LuaValue> = args.into_iter().collect();

        let x: f32 = match args_vec.get(0) {
            Some(LuaValue::Number(n)) => *n as f32,
            Some(LuaValue::Integer(n)) => *n as f32,
            _ => return Err(LuaError::runtime("spawn_circle: x must be a number")),
        };
        let y: f32 = match args_vec.get(1) {
            Some(LuaValue::Number(n)) => *n as f32,
            Some(LuaValue::Integer(n)) => *n as f32,
            _ => return Err(LuaError::runtime("spawn_circle: y must be a number")),
        };
        let radius: f32 = match args_vec.get(2) {
            Some(LuaValue::Number(n)) => *n as f32,
            Some(LuaValue::Integer(n)) => *n as f32,
            _ => return Err(LuaError::runtime("spawn_circle: radius must be a number")),
        };
        let r: f32 = match args_vec.get(3) {
            Some(LuaValue::Number(n)) => *n as f32,
            Some(LuaValue::Integer(n)) => *n as f32,
            _ => 0.5, // default gray
        };
        let g: f32 = match args_vec.get(4) {
            Some(LuaValue::Number(n)) => *n as f32,
            Some(LuaValue::Integer(n)) => *n as f32,
            _ => 0.5,
        };
        let b: f32 = match args_vec.get(5) {
            Some(LuaValue::Number(n)) => *n as f32,
            Some(LuaValue::Integer(n)) => *n as f32,
            _ => 0.5,
        };
        let component: Option<LuaComponentType> = match args_vec.get(6) {
            Some(LuaValue::String(s)) => {
                match s.to_str()?.as_ref() {
                    "Player" => Some(LuaComponentType::Player),
                    "Circle" => Some(LuaComponentType::Circle),
                    // Add more component mappings here
                    _ => None,
                }
            }
            _ => None,
        };

        queue.push_circle(SpawnCircleRequest {
            x, y, radius, r, g, b, component,
        });

        Ok(())
    })?;

    lua.globals().set("spawn_circle", spawn_circle)?;

    Ok(())
}

/// Registers the module's functions into a table (alternative to globals)
#[unsafe(export_name = "register_module")]
pub fn register_module(lua: &Lua) -> LuaResult<LuaTable> {
    let exports = lua.create_table()?;
    exports.set("hello", lua.create_function(hello)?)?;
    Ok(exports)
}