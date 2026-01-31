use mlua::prelude::*;
use std::sync::{Arc, Mutex};
use std::any::Any;
use std::collections::HashMap;

// ============================================================
// Entity Handle System - Allows Lua to reference entities
// ============================================================

/// A handle that Lua can use to reference entities
/// This is a simple wrapper around a u64 ID
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EntityHandle(pub u64);

impl IntoLua for EntityHandle {
    #[unsafe(export_name = "into_lua_entity_handle")]
    fn into_lua(self, _lua: &Lua) -> LuaResult<LuaValue> {
        Ok(LuaValue::Integer(self.0 as i64))
    }
}

impl FromLua for EntityHandle {
    #[unsafe(export_name = "from_lua_entity_handle")]
    fn from_lua(value: LuaValue, _: &Lua) -> LuaResult<Self> {
        match value {
            LuaValue::Integer(id) => Ok(EntityHandle(id as u64)),
            LuaValue::Number(n) => Ok(EntityHandle(n as u64)),
            _ => Err(LuaError::FromLuaConversionError {
                from: value.type_name(),
                to: "EntityHandle".to_string(),
                message: Some("Expected integer or number".to_string()),
            }),
        }
    }
}

// ============================================================
// Component Registry - Flexible component system
// ============================================================

/// Trait for components that can be attached to entities from Lua
pub trait LuaComponent: Send + Sync + 'static {
    /// Get the name of this component type (used in Lua)
    fn name(&self) -> &'static str;
}

/// Registry for component types that can be created from Lua
pub struct ComponentRegistry {
    creators: HashMap<String, Box<dyn Fn(&LuaTable) -> LuaResult<Box<dyn Any + Send + Sync>> + Send + Sync>>,
}

impl ComponentRegistry {
    pub fn new() -> Self {
        Self {
            creators: HashMap::new(),
        }
    }

    /// Register a component type that can be created from Lua
    pub fn register<F, T>(&mut self, name: &str, creator: F)
    where
        F: Fn(&LuaTable) -> LuaResult<T> + Send + Sync + 'static,
        T: LuaComponent + Send + Sync + 'static,
    {
        self.creators.insert(
            name.to_string(),
            Box::new(move |table| {
                let component = creator(table)?;
                Ok(Box::new(component) as Box<dyn Any + Send + Sync>)
            }),
        );
    }

    /// Create a component from a Lua table
    pub fn create(&self, name: &str, table: &LuaTable) -> LuaResult<Box<dyn Any + Send + Sync>> {
        self.creators
            .get(name)
            .ok_or_else(|| LuaError::runtime(format!("Unknown component type: {}", name)))?
            (table)
    }

    /// Check if a component type is registered
    pub fn has(&self, name: &str) -> bool {
        self.creators.contains_key(name)
    }
}

impl Default for ComponentRegistry {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================
// Spawn System - Trait-based spawnable entities
// ============================================================

/// Trait for types that can be spawned from Lua
pub trait Spawnable: Send + Sync + 'static {
    /// The name used in Lua to spawn this entity type
    fn lua_name() -> &'static str;

    /// Create a spawn request from Lua arguments
    /// Returns the request and optionally an entity handle
    fn from_lua_args(lua: &Lua, args: LuaMultiValue) -> LuaResult<(Box<dyn Any + Send + Sync>, Option<EntityHandle>)>;
}

/// Thread-safe queue for spawn requests
#[derive(Clone)]
pub struct SpawnQueue {
    requests: Arc<Mutex<Vec<(String, Box<dyn Any + Send + Sync>, Option<EntityHandle>)>>>,
    next_handle: Arc<Mutex<u64>>,
}

impl SpawnQueue {
    pub fn new() -> Self {
        Self {
            requests: Arc::new(Mutex::new(Vec::new())),
            next_handle: Arc::new(Mutex::new(1)),
        }
    }

    /// Push a spawn request
    pub fn push<T: Spawnable>(&self, request: T, handle: Option<EntityHandle>) {
        let name = T::lua_name().to_string();
        self.requests
            .lock()
            .unwrap()
            .push((name, Box::new(request), handle));
    }

    /// Drain all spawn requests
    pub fn drain(&self) -> Vec<(String, Box<dyn Any + Send + Sync>, Option<EntityHandle>)> {
        let mut queue = self.requests.lock().unwrap();
        std::mem::take(&mut *queue)
    }

    /// Generate a new entity handle
    pub fn next_handle(&self) -> EntityHandle {
        let mut next = self.next_handle.lock().unwrap();
        let handle = EntityHandle(*next);
        *next += 1;
        handle
    }
}

impl Default for SpawnQueue {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================
// Helper macros for easy function registration
// ============================================================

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

/// Macro to easily register a spawnable type
/// Usage: register_spawnable!(lua, queue, SpawnCircleRequest);
#[macro_export]
macro_rules! register_spawnable {
    ($lua:expr, $queue:expr, $type:ty) => {{
        let queue = $queue.clone();
        let spawn_fn = $lua.create_function(move |lua: &Lua, args: LuaMultiValue| {
            let (request, handle) = <$type as $crate::Spawnable>::from_lua_args(lua, args)?;
            let handle = handle.or_else(|| Some(queue.next_handle()));
            queue.push(*request.downcast::<$type>().unwrap(), handle);
            Ok(handle.map(|h| h.0 as i64).unwrap_or(0))
        })?;
        $lua.globals().set(<$type as $crate::Spawnable>::lua_name(), spawn_fn)?;
        Ok::<(), mlua::Error>(())
    }};
}

// ============================================================
// Example Spawnable Types
// ============================================================

/// A spawn request for a circle
#[derive(Debug, Clone)]
pub struct SpawnCircleRequest {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub components: Vec<String>, // Component names from Lua
}

impl Spawnable for SpawnCircleRequest {
    fn lua_name() -> &'static str {
        "spawn_circle"
    }

    fn from_lua_args(_lua: &Lua, args: LuaMultiValue) -> LuaResult<(Box<dyn Any + Send + Sync>, Option<EntityHandle>)> {
        let args_vec: Vec<LuaValue> = args.into_iter().collect();

        // Helper to extract f32 from LuaValue
        let get_f32 = |idx: usize, default: f32| -> f32 {
            match args_vec.get(idx) {
                Some(LuaValue::Number(n)) => *n as f32,
                Some(LuaValue::Integer(n)) => *n as f32,
                _ => default,
            }
        };

        let x = get_f32(0, 0.0);
        let y = get_f32(1, 0.0);
        let radius = get_f32(2, 50.0);
        let r = get_f32(3, 0.5);
        let g = get_f32(4, 0.5);
        let b = get_f32(5, 0.5);

        // Extract component names (can be strings or a table of strings)
        let mut components = Vec::new();
        if let Some(LuaValue::String(s)) = args_vec.get(6) {
            components.push(s.to_str()?.to_string());
        } else if let Some(LuaValue::Table(t)) = args_vec.get(6) {
            for pair in t.pairs::<LuaValue, String>() {
                let (_, value) = pair?;
                components.push(value);
            }
        }

        Ok((
            Box::new(SpawnCircleRequest {
                x, y, radius, r, g, b, components,
            }),
            None, // Let the queue generate the handle
        ))
    }
}

/// A spawn request for a cube
#[derive(Debug, Clone)]
pub struct SpawnCubeRequest {
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub components: Vec<String>,
}

impl Spawnable for SpawnCubeRequest {
    fn lua_name() -> &'static str {
        "spawn_cube"
    }

    fn from_lua_args(_lua: &Lua, args: LuaMultiValue) -> LuaResult<(Box<dyn Any + Send + Sync>, Option<EntityHandle>)> {
        let args_vec: Vec<LuaValue> = args.into_iter().collect();

        let get_f32 = |idx: usize, default: f32| -> f32 {
            match args_vec.get(idx) {
                Some(LuaValue::Number(n)) => *n as f32,
                Some(LuaValue::Integer(n)) => *n as f32,
                _ => default,
            }
        };

        let x = get_f32(0, 0.0);
        let y = get_f32(1, 0.0);
        let size = get_f32(2, 50.0);
        let r = get_f32(3, 0.5);
        let g = get_f32(4, 0.5);
        let b = get_f32(5, 0.5);

        let mut components = Vec::new();
        if let Some(LuaValue::String(s)) = args_vec.get(6) {
            components.push(s.to_str()?.to_string());
        } else if let Some(LuaValue::Table(t)) = args_vec.get(6) {
            for pair in t.pairs::<LuaValue, String>() {
                let (_, value) = pair?;
                components.push(value);
            }
        }

        Ok((
            Box::new(SpawnCubeRequest {
                x, y, size, r, g, b, components,
            }),
            None,
        ))
    }
}

// ============================================================
// Legacy Component Type (for backward compatibility)
// ============================================================

/// Component types that can be attached via Lua (legacy, use ComponentRegistry for new code)
#[derive(Debug, Clone)]
pub enum LuaComponentType {
    Player,
    Circle,
}

// ============================================================
// Utility Functions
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
pub fn vec_to_lua_table(lua: &Lua, vec: Vec<i32>) -> LuaResult<LuaTable> {
    vec_to_lua_table_generic::<i32>(lua, vec)
}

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

fn lua_table_to_vec<T: 'static + Send + Sync + Clone + mlua::FromLua>(_lua: &Lua, table: LuaTable) -> LuaResult<Vec<T>> {
    let mut vec = Vec::new();
    for pair in table.pairs::<LuaValue, T>() {
        let (_, value) = pair?;
        vec.push(value);
    }
    Ok(vec)
}

pub fn lua_table_to_vec_i32(_lua: &Lua, table: LuaTable) -> LuaResult<Vec<i32>> {
    lua_table_to_vec::<i32>(_lua, table)
}

pub fn lua_table_to_vec_f64(_lua: &Lua, table: LuaTable) -> LuaResult<Vec<f64>> {
    lua_table_to_vec::<f64>(_lua, table)
}

pub fn lua_table_to_vec_string(_lua: &Lua, table: LuaTable) -> LuaResult<Vec<String>> {
    lua_table_to_vec::<String>(_lua, table)
}

// ============================================================
// Entity Query System - Allows Lua to query entities
// ============================================================

/// Registry that maps EntityHandle to component names for querying
/// This allows Lua to query entities by component type
#[derive(Clone, Default)]
pub struct EntityQueryRegistry {
    /// Maps component name -> Vec of EntityHandles that have that component
    component_to_handles: Arc<Mutex<HashMap<String, Vec<EntityHandle>>>>,
    /// Maps EntityHandle -> component names (for reverse lookup)
    handle_to_components: Arc<Mutex<HashMap<EntityHandle, Vec<String>>>>,
}

impl EntityQueryRegistry {
    pub fn new() -> Self {
        Self {
            component_to_handles: Arc::new(Mutex::new(HashMap::new())),
            handle_to_components: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Register an entity with its components
    pub fn register_entity(&self, handle: EntityHandle, component_names: Vec<String>) {
        let mut comp_to_handles = self.component_to_handles.lock().unwrap();
        let mut handle_to_comp = self.handle_to_components.lock().unwrap();

        // Remove old component associations
        if let Some(old_components) = handle_to_comp.get(&handle) {
            for comp_name in old_components {
                if let Some(handles) = comp_to_handles.get_mut(comp_name) {
                    handles.retain(|&h| h != handle);
                }
            }
        }

        // Add new associations
        for comp_name in &component_names {
            comp_to_handles
                .entry(comp_name.clone())
                .or_insert_with(Vec::new)
                .push(handle);
        }

        handle_to_comp.insert(handle, component_names);
    }

    /// Query entities by component name
    pub fn query_component(&self, component_name: &str) -> Vec<EntityHandle> {
        self.component_to_handles
            .lock()
            .unwrap()
            .get(component_name)
            .cloned()
            .unwrap_or_default()
    }

    /// Get all components for an entity
    pub fn get_entity_components(&self, handle: EntityHandle) -> Vec<String> {
        self.handle_to_components
            .lock()
            .unwrap()
            .get(&handle)
            .cloned()
            .unwrap_or_default()
    }

    /// Remove an entity from the registry
    pub fn remove_entity(&self, handle: EntityHandle) {
        let mut comp_to_handles = self.component_to_handles.lock().unwrap();
        let mut handle_to_comp = self.handle_to_components.lock().unwrap();

        if let Some(components) = handle_to_comp.remove(&handle) {
            for comp_name in components {
                if let Some(handles) = comp_to_handles.get_mut(&comp_name) {
                    handles.retain(|&h| h != handle);
                }
            }
        }
    }
}

// ============================================================
// Registration Functions
// ============================================================

/// Registers all global functions into the Lua state.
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

/// Registers query functions that allow Lua to query entities by component.
#[unsafe(export_name = "register_query_functions")]
pub fn register_query_functions(lua: &Lua, registry: EntityQueryRegistry) -> LuaResult<()> {
    // Clone registry for each closure
    let reg1 = registry.clone();
    let reg2 = registry.clone();

    // query_component(component_name) -> returns table of entity handles
    let query_component_fn = lua.create_function(move |lua: &Lua, component_name: String| -> LuaResult<LuaTable> {
        let handles = reg1.query_component(&component_name);
        let table = lua.create_table()?;
        for (i, handle) in handles.iter().enumerate() {
            table.set(i + 1, handle.0 as i64)?;
        }
        Ok(table)
    })?;

    // query_entity(handle) -> returns table of component names
    let query_entity_fn = lua.create_function(move |lua: &Lua, handle_id: i64| -> LuaResult<LuaTable> {
        let handle = EntityHandle(handle_id as u64);
        let components = reg2.get_entity_components(handle);
        let table = lua.create_table()?;
        for (i, comp_name) in components.iter().enumerate() {
            table.set(i + 1, comp_name.clone())?;
        }
        Ok(table)
    })?;

    lua.globals().set("query_component", query_component_fn)?;
    lua.globals().set("query_entity", query_entity_fn)?;

    Ok(())
}

/// Registers spawn functions that use the provided SpawnQueue.
/// This automatically registers all types that implement Spawnable.
#[unsafe(export_name = "register_spawn_functions")]
pub fn register_spawn_functions(lua: &Lua, spawn_queue: SpawnQueue) -> LuaResult<()> {
    register_spawnable!(lua, spawn_queue, SpawnCircleRequest);
    register_spawnable!(lua, spawn_queue, SpawnCubeRequest);
    // Add more spawnable types here as needed
    Ok(())
}

/// Registers the module's functions into a table (alternative to globals)
#[unsafe(export_name = "register_module")]
pub fn register_module(lua: &Lua) -> LuaResult<LuaTable> {
    let exports = lua.create_table()?;
    exports.set("hello", lua.create_function(hello)?)?;
    Ok(exports)
}
