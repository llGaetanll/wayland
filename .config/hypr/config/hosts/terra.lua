-- terra: desktop, GTX 1080, two Dell U3223QE (31.5" 4K) side by side.
--
-- Scale 1: at 2 (the Xft.dpi 192 the X setup used) everything was too big.
-- Positions are in logical pixels, so the right monitor starts at 3840 / scale.
-- Rules are by port: swapping the cables swaps the sides.
hl.monitor({ output = "HDMI-A-1", mode = "3840x2160@60", position = "0x0",    scale = 1 })
hl.monitor({ output = "DP-2",     mode = "3840x2160@60", position = "3840x0", scale = 1 })
