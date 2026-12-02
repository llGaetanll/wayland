-- What this machine is, for the few settings that differ between machines.
-- Detected from the hardware where possible, so most of the config does not
-- need to know which machine it is on at all.

local function exists(path)
    local f = io.open(path, "r")
    if f then f:close() end
    return f ~= nil
end

local function hostname()
    local f = io.open("/etc/hostname", "r")
    if not f then return nil end
    local name = f:read("l")
    f:close()
    return name and name:match("^%s*(.-)%s*$")
end

local config = (os.getenv("XDG_CONFIG_HOME") or (os.getenv("HOME") .. "/.config")) .. "/hypr"

return {
    exists   = exists,
    hostname = hostname(),
    config   = config,
    -- The proprietary driver is loaded; nouveau and the open kernel modules
    -- built without it do not create this.
    nvidia   = exists("/proc/driver/nvidia/version"),
}
