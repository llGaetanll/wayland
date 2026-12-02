local hw = require "config.hw"

-- Any output without a rule of its own: its preferred mode, placed to the right
-- of the others. Enough for a machine nobody has described yet.
hl.monitor({ output = "", mode = "preferred", position = "auto", scale = 1.0 })

-- Laptop panel. Only a laptop has an eDP output, so this is safe everywhere.
hl.monitor({ output = "eDP-1", mode = "preferred", position = "auto", scale = 1.0 })

-- Exact layouts for known machines, in config/hosts/<hostname>.lua. Checked for
-- first rather than pcall'd, so an error inside a host file still surfaces.
if hw.hostname and hw.exists(hw.config .. "/config/hosts/" .. hw.hostname .. ".lua") then
    require("config.hosts." .. hw.hostname)
end
