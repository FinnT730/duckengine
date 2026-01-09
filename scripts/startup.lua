-- DuckEngine Startup Script
-- This script runs when the game starts

print("=== DuckEngine Lua Startup ===")

-- Spawn the player (red circle) at origin
spawn_circle(0, 0, 50, 1.0, 0.0, 0.0, "Player")

-- Spawn some static circles with the Circle component
spawn_circle(100, 100, 30, 0.0, 1.0, 0.0, "Circle")   -- green
spawn_circle(-100, 50, 25, 0.0, 0.0, 1.0, "Circle")   -- blue
spawn_circle(50, -150, 40, 1.0, 1.0, 0.0, "Circle")   -- yellow

-- Spawn random circles using a loop
for i = 1, 10 do
    local x = rand(-300, 300)
    local y = rand(-200, 200)
    local r = rand(0, 100) / 100  -- normalize to 0-1
    local g = rand(0, 100) / 100
    local b = rand(0, 100) / 100
    spawn_circle(x, y, 15, r, g, b, "Circle")
end

print("Spawned player and " .. 13 .. " circles!")

