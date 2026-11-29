-- Visualizer stress test: makes render() as slow as you like, to check the
-- rest of the app stays smooth (open Help > Profiler while it runs).
-- Settings (the Settings button above the visualizer):
--   Load: busy work each frame, in millions of math steps.
--   Fill: full-screen translucent layers drawn each frame (pixel cost).
--   Spikes: every few seconds, one frame takes Spike load instead.
-- The readout shows the script's own frame rate. The spinner moves by TIME,
-- so it stays in place when frames are slow; only its smoothness drops.

settings_preset("Light", { load = 0, fill = 0, spikes = false })
settings_preset("Over budget (~30 fps)", { load = 1.5, fill = 0, spikes = false })
settings_preset("Crawling (~5 fps)", { load = 8, fill = 0, spikes = false })
settings_preset("Pixel heavy", { load = 0, fill = 150, spikes = false })
settings_preset("Hitch every 2 s", { load = 0, fill = 0, spikes = true, spike_load = 10, spike_every = 2 })

local frames, since, fps = 0, 0, 0
local next_spike = 0
local sink = 0

local function burn(millions)
    local x = sink
    for i = 1, math.floor(millions * 1000000) do
        x = (x * 1.0000001 + i) % 1000003
    end
    sink = x
end

function render(width, height, left, right)
    local load = setting_float("load", 0, 0, 30, { info = "Busy work each frame, in millions of math steps. 1 is roughly 20 ms on a desktop, more on a phone." })
    local fill = setting_int("fill", 0, 0, 200, { info = "Full-screen translucent layers drawn each frame." })
    local spikes = setting_bool("spikes", false, { group = "Spikes", info = "Every few seconds, one frame does the spike load instead." })
    local spike_load = setting_float("spike_load", 10, 0.5, 50, { group = "Spikes", info = "Millions of math steps in a spike frame." })
    local spike_every = setting_float("spike_every", 2, 0.5, 10, { group = "Spikes", info = "Seconds between spikes." })

    local spiking = spikes and TIME >= next_spike
    if spiking then
        next_spike = TIME + spike_every
    end
    burn(spiking and spike_load or load)

    clear({ r = 12, g = 14, b = 20 })
    for i = 1, fill do
        rect(0, 0, width, height, hsv((i * 37 + TIME * 90) % 360, 0.6, 0.8, 0.02))
    end

    -- The script's frame rate, over the last half second.
    frames = frames + 1
    if TIME - since >= 0.5 then
        fps = frames / (TIME - since)
        frames, since = 0, TIME
    end

    -- Spinner: one turn a second, by the clock.
    local cx, cy = width / 2, height / 2
    local r = math.min(width, height) * 0.3
    local a = TIME * 2 * math.pi
    circle_outline(cx, cy, r, { r = 60, g = 70, b = 90 }, 2)
    line(cx, cy, cx + math.cos(a) * r, cy + math.sin(a) * r, { r = 80, g = 200, b = 255 }, 4)

    -- Audio, so you can see when pictures lag the sound.
    local n = #left
    if n > 1 then
        local step = width / (n - 1)
        for i = 2, n do
            line((i - 2) * step, cy + left[i - 1] * r, (i - 1) * step, cy + left[i] * r, { r = 255, g = 180, b = 80, a = 0.7 })
        end
    end

    local white = { r = 255, g = 255, b = 255 }
    text(8, 8, string.format("script %.1f fps   DT %.1f ms", fps, DT * 1000), white, 16)
    text(8, 28, string.format("load %.1f M   fill %d%s", load, fill, spiking and "   SPIKE" or ""), white, 16)
end
