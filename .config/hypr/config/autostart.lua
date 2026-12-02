local hw = require "config.hw"

-- A machine's own wallpaper, in config/hosts/<hostname>.hyprpaper.conf, wins
-- over hyprpaper.conf: the image is a file on that machine, not in git.
local paper = hw.hostname and (hw.config .. "/config/hosts/" .. hw.hostname .. ".hyprpaper.conf")
if paper and hw.exists(paper) then
    hl.on("hyprland.start", function() hl.exec_cmd("hyprpaper -c " .. paper) end)
else
    hl.on("hyprland.start", function() hl.exec_cmd("hyprpaper") end)
end

-- Audio stack (also required for Bluetooth audio)
hl.on("hyprland.start", function() hl.exec_cmd("pipewire") end)
hl.on("hyprland.start", function() hl.exec_cmd("wireplumber") end)
hl.on("hyprland.start", function() hl.exec_cmd("pipewire-pulse") end)
