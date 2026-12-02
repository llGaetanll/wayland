-- terra: desktop, GTX 1080, two Dell U3223QE (31.5" 4K) side by side.
--
-- Scale 2 matches the Xft.dpi 192 the X setup used. Positions are in logical
-- pixels, so the right monitor starts at 3840 / 2 = 1920. Rules are by port:
-- swapping the cables swaps the sides.
hl.monitor({ output = "HDMI-A-1", mode = "3840x2160@60", position = "0x0",    scale = 2 })
hl.monitor({ output = "DP-2",     mode = "3840x2160@60", position = "1920x0", scale = 2 })
