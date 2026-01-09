-- vec_table_examples.lua
-- Examples demonstrating Vec <-> Table conversions between Rust and Lua

print("=== Vec/Table Conversion Examples ===")

-- =====================================================
-- Example 1: Lua table to Rust Vec conversions
-- =====================================================

-- Create Lua tables of different types
local int_table = {10, 20, 30, 40, 50}
local float_table = {1.5, 2.7, 3.14, 9.8}
local string_table = {"apple", "banana", "cherry"}

-- These can be passed to Rust functions that expect Vec<T>
-- The toVecInt, toVecFloat, toVecString functions convert them

print("Integer table: " .. table.concat(int_table, ", "))
print("Float table: " .. table.concat(float_table, ", "))
print("String table: " .. table.concat(string_table, ", "))

-- =====================================================
-- Example 2: Rust Vec to Lua table conversion
-- =====================================================

-- fromVec converts a Rust Vec<i32> to a Lua table
local lua_table = fromVec({1, 2, 3, 4, 5})
print("\nConverted from Rust Vec:")
for i, v in ipairs(lua_table) do
    print("  Index " .. i .. " = " .. v)
end

-- =====================================================
-- Example 3: Practical usage - Generate and use data
-- =====================================================

-- Generate random positions and store in a table
local positions = {}
for i = 1, 5 do
    positions[i] = {x = rand(-200, 200), y = rand(-200, 200)}
end

print("\nGenerated positions:")
for i, pos in ipairs(positions) do
    print("  Position " .. i .. ": x=" .. pos.x .. ", y=" .. pos.y)
end

-- Spawn circles at those positions
for i, pos in ipairs(positions) do
    spawn_circle(pos.x, pos.y, 10 + i * 2, 0.2, 0.8, 0.2, "Circle")
end

print("\nVec/Table examples complete!")

