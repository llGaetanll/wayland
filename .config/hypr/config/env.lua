local hw = require "config.hw"

-- Cursor theming
hl.env("XCURSOR_THEME", "WhiteSur-cursors")
hl.env("XCURSOR_SIZE", "24")
hl.env("HYPRCURSOR_THEME", "WhiteSur-cursors")
hl.env("HYPRCURSOR_SIZE", "24")

-- NVIDIA's proprietary driver. GLVND otherwise picks Mesa for GLX and XWayland
-- apps render through llvmpipe. Hardware cursors are already off in options.lua,
-- which NVIDIA also needs.
if hw.nvidia then
    hl.env("__GLX_VENDOR_LIBRARY_NAME", "nvidia")
    -- VA-API through NVDEC; only when libva-nvidia-driver is installed, since
    -- pointing LIBVA at a missing driver breaks video decode outright.
    if hw.exists("/usr/lib/dri/nvidia_drv_video.so") then
        hl.env("LIBVA_DRIVER_NAME", "nvidia")
        hl.env("NVD_BACKEND", "direct")
    end
end
