// lua_utils.rs
// Utility functions for Lua-Rust interop, especially Vec <-> Table conversions

use DuckEngine::{
    lua_table_to_vec_f64, lua_table_to_vec_i32, lua_table_to_vec_string, vec_to_lua_table_generic,
};
use mlua::prelude::*;

/// Demonstrates getting a Vec from Lua and using it in Rust
pub fn demo_lua_to_rust_vec(lua: &Lua) {
    println!("\n=== Rust: Receiving Vec from Lua ===");

    // Execute Lua code that creates a table
    lua.load(
        r#"
        -- Create a global table that Rust will read
        my_integers = {100, 200, 300, 400, 500}
        my_floats = {1.1, 2.2, 3.3, 4.4}
        my_strings = {"hello", "from", "lua"}
    "#,
    )
    .exec()
    .expect("Failed to create Lua tables");

    // Get the tables from Lua globals
    let globals = lua.globals();

    // Convert Lua table to Rust Vec<i32>
    let int_table: LuaTable = globals.get("my_integers").expect("my_integers not found");
    let int_vec: Vec<i32> =
        lua_table_to_vec_i32(lua, int_table).expect("Failed to convert int table");
    println!("Rust received integers: {:?}", int_vec);
    println!("Sum of integers: {}", int_vec.iter().sum::<i32>());

    // Convert Lua table to Rust Vec<f64>
    let float_table: LuaTable = globals.get("my_floats").expect("my_floats not found");
    let float_vec: Vec<f64> =
        lua_table_to_vec_f64(lua, float_table).expect("Failed to convert float table");
    println!("Rust received floats: {:?}", float_vec);
    println!(
        "Average of floats: {}",
        float_vec.iter().sum::<f64>() / float_vec.len() as f64
    );

    // Convert Lua table to Rust Vec<String>
    let string_table: LuaTable = globals.get("my_strings").expect("my_strings not found");
    let string_vec: Vec<String> =
        lua_table_to_vec_string(lua, string_table).expect("Failed to convert string table");
    println!("Rust received strings: {:?}", string_vec);
    println!("Joined strings: {}", string_vec.join(" "));
}

/// Demonstrates sending a Vec from Rust to Lua
pub fn demo_rust_to_lua_vec(lua: &Lua) {
    println!("\n=== Rust: Sending Vec to Lua ===");

    // Create Rust vectors
    let rust_integers: Vec<i32> = vec![10, 20, 30, 40, 50];
    let rust_floats: Vec<f64> = vec![1.5, 2.5, 3.5, 4.5];
    let rust_strings: Vec<String> =
        vec!["rust".to_string(), "says".to_string(), "hello".to_string()];

    println!("Rust sending integers: {:?}", rust_integers);
    println!("Rust sending floats: {:?}", rust_floats);
    println!("Rust sending strings: {:?}", rust_strings);

    // Convert Rust Vec to Lua table and set as global
    let int_table =
        vec_to_lua_table_generic(lua, rust_integers).expect("Failed to convert int vec");
    let float_table =
        vec_to_lua_table_generic(lua, rust_floats).expect("Failed to convert float vec");
    let string_table =
        vec_to_lua_table_generic(lua, rust_strings).expect("Failed to convert string vec");

    let globals = lua.globals();
    globals
        .set("rust_integers", int_table)
        .expect("Failed to set rust_integers");
    globals
        .set("rust_floats", float_table)
        .expect("Failed to set rust_floats");
    globals
        .set("rust_strings", string_table)
        .expect("Failed to set rust_strings");

    // Let Lua use the data
    lua.load(
        r#"
        print("\nLua received from Rust:")
        
        print("  Integers: " .. table.concat(rust_integers, ", "))
        local int_sum = 0
        for _, v in ipairs(rust_integers) do int_sum = int_sum + v end
        print("  Sum: " .. int_sum)
        
        print("  Floats: " .. table.concat(rust_floats, ", "))
        
        print("  Strings: " .. table.concat(rust_strings, " "))
    "#,
    )
    .exec()
    .expect("Lua failed to process Rust data");
}

/// Demonstrates a round-trip: Rust -> Lua -> Rust
pub fn demo_round_trip(lua: &Lua) {
    println!("\n=== Round Trip: Rust -> Lua -> Rust ===");

    // Start with Rust data
    let original: Vec<i32> = vec![1, 2, 3, 4, 5];
    println!("Original Rust Vec: {:?}", original);

    // Send to Lua
    let lua_table = vec_to_lua_table_generic(lua, original.clone()).expect("Failed to convert");
    lua.globals()
        .set("round_trip_data", lua_table)
        .expect("Failed to set global");

    // Lua modifies it
    lua.load(
        r#"
        print("Lua received: " .. table.concat(round_trip_data, ", "))
        -- Double each value
        for i, v in ipairs(round_trip_data) do
            round_trip_data[i] = v * 2
        end
        print("Lua modified: " .. table.concat(round_trip_data, ", "))
    "#,
    )
    .exec()
    .expect("Lua modification failed");

    // Get it back in Rust
    let modified_table: LuaTable = lua
        .globals()
        .get("round_trip_data")
        .expect("round_trip_data not found");
    let modified_vec: Vec<i32> =
        lua_table_to_vec_i32(lua, modified_table).expect("Failed to convert back");
    println!("Rust received back: {:?}", modified_vec);
}

/// Run all demos
pub fn run_all_demos(lua: &Lua) {
    println!("\n========================================");
    println!("    Lua <-> Rust Vec/Table Demos");
    println!("========================================");

    demo_lua_to_rust_vec(lua);
    demo_rust_to_lua_vec(lua);
    demo_round_trip(lua);

    println!("\n========================================");
    println!("    Demos Complete!");
    println!("========================================\n");
}
