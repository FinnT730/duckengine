-- Runtime Script Example
-- This script can be loaded at any time during gameplay

print("=== Runtime Script Loaded ===")

-- Example: Spawn a ring of circles around a point
-- function spawn_ring(center_x, center_y, radius, count, r, g, b)
--     for i = 1, count do
--         local angle = (i / count) * 2 * 3.14159
--         local x = center_x + radius * math.cos(angle)
--         local y = center_y + radius * math.sin(angle)
--         spawn_circle(x, y, 10, r, g, b, "Circle")
--     end
-- end
--
-- -- Example: Spawn a grid of circles
-- function spawn_grid(start_x, start_y, cols, rows, spacing)
--     for row = 0, rows - 1 do
--         for col = 0, cols - 1 do
--             local x = start_x + col * spacing
--             local y = start_y + row * spacing
--             local r = col / cols
--             local g = row / rows
--             local b = 0.5
--             spawn_circle(x, y, 8, r, g, b, "Circle")
--         end
--     end
-- end
--
-- -- Run the examples
-- spawn_ring(0, 0, 150, 12, 1.0, 0.5, 0.0)  -- Orange ring around origin
-- spawn_grid(-200, -150, 5, 4, 40)           -- 5x4 grid of circles
--
-- print("Runtime script completed!")

local circles = query_component("Circle")
print("Found " .. #circles .. " circles")

