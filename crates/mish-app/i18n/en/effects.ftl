# SPDX-License-Identifier: GPL-3.0-only
# Effects: effect-<effect> is its name, effect-<effect>-<parameter> that of a parameter, and
# with -<item> after it that of a choice in a menu.

effects-category-blur = Blur & Sharpen
effects-category-channel = Channels
effects-category-color = Colour
effects-category-control = Expression Controls
effects-category-distort = Distort
effects-category-generate = Generate
effects-category-key = Keying
effects-category-noise = Noise & Grain
effects-category-stylize = Stylize
effects-category-time = Time
effects-category-transition = Transitions

effects-search = Search effects and presets
effects-presets = My Presets
effects-apply = Apply to Selected Layers
effects-add = Add an effect
effects-on = Effect is on
pick-color = Take a Colour from the Picture
pick-objects = Choose Objects in the Picture
effects-reset = Reset
effects-pick-layer = Select a layer with a picture
effects-none = No effects
effects-none-hint = Drag one here or add it with the plus
effects-no-picture = This layer has no picture to change, but it can have controls for expressions
effects-only-sound = This layer is only heard. Add Sound Spectrum or Sound Wave from Generate to see it, or controls for expressions
effects-locked = The layer is locked
effects-unknown = This version of the program does not have this effect. It stays in the project as it is
effects-preset-title = Save Preset
effects-preset-replaces = Replaces the preset with this name
effects-preset-saved = Preset saved: { $name }
effects-preset-failed = The preset could not be changed: { $why }
effects-delete-preset = Delete Preset
effects-delete-for-good = Delete for good
effects-broken-presets = { $n ->
    [one] { $n } preset file cannot be read
   *[other] { $n } preset files cannot be read
}

curve-add = Add a point
curve-point = Point { $n }
curve-input = Input
curve-output = Output
curve-delete = Delete Point
curve-straight = Straighten

table-choose = Choose a file…
table-missing = { $file } was not found, the effect changes nothing
table-unreadable = { $file } cannot be read as a LUT, the effect changes nothing

effect-box_blur = Box Blur
effect-box_blur-radius = Radius
effect-box_blur-iterations = Iterations
effect-box_blur-directions = Directions
effect-box_blur-directions-both = Both
effect-box_blur-directions-across = Horizontal
effect-box_blur-directions-down = Vertical
effect-box_blur-keep_shape = Keep Outline

effect-channel_blur = Channel Blur
effect-channel_blur-red = Red Radius
effect-channel_blur-green = Green Radius
effect-channel_blur-blue = Blue Radius
effect-channel_blur-alpha = Opacity Radius
effect-channel_blur-directions = Directions
effect-channel_blur-directions-both = Both
effect-channel_blur-directions-across = Horizontal
effect-channel_blur-directions-down = Vertical

effect-directional_blur = Directional Blur
effect-directional_blur-direction = Direction
effect-directional_blur-length = Length

effect-gaussian_blur = Gaussian Blur
effect-gaussian_blur-radius = Radius
effect-gaussian_blur-directions = Directions
effect-gaussian_blur-directions-both = Both
effect-gaussian_blur-directions-across = Horizontal
effect-gaussian_blur-directions-down = Vertical
effect-gaussian_blur-keep_shape = Keep Outline

effect-lens_blur = Lens Blur
effect-lens_blur-radius = Radius
effect-lens_blur-shape = Iris Shape
effect-lens_blur-shape-circle = Circle
effect-lens_blur-shape-three = 3 Blades
effect-lens_blur-shape-four = 4 Blades
effect-lens_blur-shape-five = 5 Blades
effect-lens_blur-shape-six = 6 Blades
effect-lens_blur-shape-seven = 7 Blades
effect-lens_blur-shape-eight = 8 Blades
effect-lens_blur-rotation = Rotation
effect-lens_blur-roundness = Roundness
effect-lens_blur-highlights = Highlight Gain
effect-lens_blur-threshold = Highlight Threshold
effect-lens_blur-map = Depth Map
effect-lens_blur-place = Map Placement
effect-lens_blur-place-stretched = Stretched over the Layer
effect-lens_blur-place-in_place = In Its Place
effect-lens_blur-focus = Depth in Focus

effect-map_blur = Blur by Map
effect-map_blur-radius = Radius
effect-map_blur-map = Map Layer
effect-map_blur-place = Map Placement
effect-map_blur-place-stretched = Stretched over the Layer
effect-map_blur-place-in_place = In Its Place
effect-map_blur-invert = Dark Is Blurred

effect-sharpen = Sharpen
effect-sharpen-amount = Amount
effect-sharpen-radius = Radius
effect-sharpen-threshold = Threshold

effect-spin_blur = Spin Blur
effect-spin_blur-center = Centre
effect-spin_blur-angle = Angle

effect-surface_blur = Edge-Preserving Blur
effect-surface_blur-radius = Radius
effect-surface_blur-threshold = Threshold
effect-surface_blur-view = View
effect-surface_blur-view-picture = Picture
effect-surface_blur-view-edges = Edges
effect-surface_blur-view-both = Edges over the Picture

effect-zoom_blur = Zoom Blur
effect-zoom_blur-center = Centre
effect-zoom_blur-amount = Amount

effect-color_balance = Colour Balance
effect-color_balance-shadow_red = Shadows: Red
effect-color_balance-shadow_green = Shadows: Green
effect-color_balance-shadow_blue = Shadows: Blue
effect-color_balance-middle_red = Midtones: Red
effect-color_balance-middle_green = Midtones: Green
effect-color_balance-middle_blue = Midtones: Blue
effect-color_balance-light_red = Highlights: Red
effect-color_balance-light_green = Highlights: Green
effect-color_balance-light_blue = Highlights: Blue
effect-color_balance-keep_light = Preserve Luminosity

effect-curves = Curves
effect-curves-all = All Colours
effect-curves-red = Red
effect-curves-green = Green
effect-curves-blue = Blue
effect-curves-alpha = Alpha

effect-exposure = Exposure
effect-exposure-stops = Stops
effect-exposure-offset = Offset
effect-exposure-gamma = Gamma

effect-hue_saturation = Hue/Saturation
effect-hue_saturation-range = Colours
effect-hue_saturation-range-all = All
effect-hue_saturation-range-reds = Reds
effect-hue_saturation-range-yellows = Yellows
effect-hue_saturation-range-greens = Greens
effect-hue_saturation-range-cyans = Cyans
effect-hue_saturation-range-blues = Blues
effect-hue_saturation-range-magentas = Magentas
effect-hue_saturation-hue = Hue
effect-hue_saturation-saturation = Saturation
effect-hue_saturation-lightness = Lightness
effect-hue_saturation-colorize = Colorize

effect-levels = Levels
effect-levels-channel = Channel
effect-levels-channel-all = All Colours
effect-levels-channel-red = Red
effect-levels-channel-green = Green
effect-levels-channel-blue = Blue
effect-levels-channel-alpha = Alpha
effect-levels-black = Input Black
effect-levels-white = Input White
effect-levels-gamma = Gamma
effect-levels-out_black = Output Black
effect-levels-out_white = Output White
effect-levels-clip_black = Clip Below Black
effect-levels-clip_white = Clip Above White

effect-lut = Apply LUT
effect-lut-file = File
effect-lut-amount = Amount

effect-photo_filter = Photo Filter
effect-photo_filter-color = Colour
effect-photo_filter-density = Density
effect-photo_filter-keep_light = Preserve Luminosity

effect-tint = Tint
effect-tint-black = Black Becomes
effect-tint-white = White Becomes
effect-tint-amount = Amount

effect-tritone = Tritone
effect-tritone-shadows = Shadows
effect-tritone-middle = Midtones
effect-tritone-highlights = Highlights
effect-tritone-amount = Amount

effect-fill = Fill
effect-fill-color = Colour
effect-fill-amount = Amount

effect-four_colors = Four-Colour Gradient
effect-four_colors-point_1 = Point 1
effect-four_colors-color_1 = Colour 1
effect-four_colors-point_2 = Point 2
effect-four_colors-color_2 = Colour 2
effect-four_colors-point_3 = Point 3
effect-four_colors-color_3 = Colour 3
effect-four_colors-point_4 = Point 4
effect-four_colors-color_4 = Colour 4
effect-four_colors-softness = Softness
effect-four_colors-scatter = Scatter
effect-four_colors-amount = Amount

effect-gradient = Gradient
effect-gradient-start = Start
effect-gradient-start_color = Start Colour
effect-gradient-end = End
effect-gradient-end_color = End Colour
effect-gradient-shape = Shape
effect-gradient-shape-linear = Linear
effect-gradient-shape-radial = Radial
effect-gradient-scatter = Scatter
effect-gradient-amount = Amount

effect-drop_shadow = Drop Shadow
effect-drop_shadow-color = Colour
effect-drop_shadow-opacity = Opacity
effect-drop_shadow-direction = Direction
effect-drop_shadow-distance = Distance
effect-drop_shadow-softness = Softness
effect-drop_shadow-only = Shadow Only

effect-glow = Glow
effect-glow-threshold = Threshold
effect-glow-radius = Radius
effect-glow-intensity = Intensity
effect-glow-colors = Colours
effect-glow-colors-own = Of the Layer
effect-glow-colors-chosen = Chosen
effect-glow-color = Colour
effect-glow-mode = Mode
effect-glow-mode-add = Add
effect-glow-mode-screen = Screen
effect-glow-only = Glow Only

effect-mirror = Mirror
effect-mirror-center = Centre
effect-mirror-angle = Angle

effect-offset = Offset
effect-offset-center = New Centre
effect-offset-original = Original

effect-gradient_wipe = Gradient Wipe
effect-gradient_wipe-completion = Completion
effect-gradient_wipe-softness = Softness
effect-gradient_wipe-invert = Bright First
effect-gradient_wipe-map = Map Layer
effect-gradient_wipe-place = Map Placement
effect-gradient_wipe-place-stretched = Stretched over the Layer
effect-gradient_wipe-place-in_place = In Its Place

effect-linear_wipe = Linear Wipe
effect-linear_wipe-completion = Completion
effect-linear_wipe-angle = Direction
effect-linear_wipe-feather = Feather

effect-radial_wipe = Radial Wipe
effect-radial_wipe-completion = Completion
effect-radial_wipe-start = Start Angle
effect-radial_wipe-center = Centre
effect-radial_wipe-way = Way
effect-radial_wipe-way-clockwise = Clockwise
effect-radial_wipe-way-counterclockwise = Counterclockwise
effect-radial_wipe-way-both = Both Ways
effect-radial_wipe-feather = Feather

effect-motion_tile = Motion Tile
effect-motion_tile-center = Tile Centre
effect-motion_tile-tile_width = Tile Width
effect-motion_tile-tile_height = Tile Height
effect-motion_tile-output_width = Output Width
effect-motion_tile-output_height = Output Height
effect-motion_tile-mirror = Mirror Edges
effect-motion_tile-phase = Phase
effect-motion_tile-rows = Shift Rows

effect-transform = Transform
effect-transform-anchor = Anchor Point
effect-transform-position = Position
effect-transform-uniform = Uniform Scale
effect-transform-scale = Scale
effect-transform-scale_width = Scale Width
effect-transform-skew = Skew
effect-transform-skew_axis = Skew Axis
effect-transform-rotation = Rotation
effect-transform-opacity = Opacity

effect-bend = Bend
effect-bend-kind = Shape
effect-bend-kind-arc = Arc
effect-bend-kind-arc_lower = Lower Edge
effect-bend-kind-arc_upper = Upper Edge
effect-bend-kind-arch = Arch
effect-bend-kind-bulge = Barrel
effect-bend-kind-flag = Flag
effect-bend-kind-wave = Wave Inside
effect-bend-kind-fish = Fish
effect-bend-kind-rise = Rise
effect-bend-kind-inflate = Inflate
effect-bend-kind-squeeze = Squeeze
effect-bend-kind-shell_lower = Lower Shell
effect-bend-kind-shell_upper = Upper Shell
effect-bend-axis = Along
effect-bend-axis-across = The Width
effect-bend-axis-down = The Height
effect-bend-bend = Bend
effect-bend-horizontal = Lean to the Side
effect-bend-vertical = Lean Back

effect-bulge = Bulge
effect-bulge-center = Centre
effect-bulge-horizontal = Horizontal Radius
effect-bulge-vertical = Vertical Radius
effect-bulge-amount = Amount

effect-corner_pin = Corner Pin
effect-corner_pin-upper_left = Upper Left
effect-corner_pin-upper_right = Upper Right
effect-corner_pin-lower_left = Lower Left
effect-corner_pin-lower_right = Lower Right

effect-displacement_map = Displacement Map
effect-displacement_map-map = Map Layer
effect-displacement_map-place = Map Placement
effect-displacement_map-place-stretched = Stretched over the Layer
effect-displacement_map-place-in_place = In Its Place
effect-displacement_map-horizontal_by = Horizontal By
effect-displacement_map-horizontal_by-red = Red
effect-displacement_map-horizontal_by-green = Green
effect-displacement_map-horizontal_by-blue = Blue
effect-displacement_map-horizontal_by-alpha = Alpha
effect-displacement_map-horizontal_by-luminance = Luminance
effect-displacement_map-horizontal_by-lightness = Lightness
effect-displacement_map-horizontal_by-saturation = Saturation
effect-displacement_map-horizontal_by-hue = Hue
effect-displacement_map-horizontal_by-off = Off
effect-displacement_map-horizontal = Horizontal, Most
effect-displacement_map-vertical_by = Vertical By
effect-displacement_map-vertical_by-red = Red
effect-displacement_map-vertical_by-green = Green
effect-displacement_map-vertical_by-blue = Blue
effect-displacement_map-vertical_by-alpha = Alpha
effect-displacement_map-vertical_by-luminance = Luminance
effect-displacement_map-vertical_by-lightness = Lightness
effect-displacement_map-vertical_by-saturation = Saturation
effect-displacement_map-vertical_by-hue = Hue
effect-displacement_map-vertical_by-off = Off
effect-displacement_map-vertical = Vertical, Most
effect-displacement_map-wrap = Wrap Around

effect-lens_distortion = Lens Distortion
effect-lens_distortion-field_of_view = Field of View
effect-lens_distortion-reverse = Straighten
effect-lens_distortion-along = Measured Along
effect-lens_distortion-along-width = Width
effect-lens_distortion-along-height = Height
effect-lens_distortion-along-diagonal = Diagonal
effect-lens_distortion-center = Centre

effect-enlarge = Enlarge with Details
effect-enlarge-center = Centre
effect-enlarge-scale = Scale
effect-enlarge-detail = Detail
effect-enlarge-noise = Remove Noise

effect-reshape = Reshape
effect-reshape-first = First Outline
effect-reshape-second = Second Outline
effect-reshape-limit = Limit
effect-reshape-amount = Amount
effect-reshape-shift = Shift Along the Outline

effect-smear = Smear
effect-smear-part = Part
effect-smear-way = Path
effect-smear-amount = Amount
effect-smear-reach = Reach
effect-smear-turn = Turn
effect-smear-size = Size at the End

effect-magnify = Magnify
effect-magnify-center = Centre
effect-magnify-magnification = Magnification
effect-magnify-size = Size
effect-magnify-link = Grows with Magnification
effect-magnify-link-none = Nothing
effect-magnify-link-size = Size
effect-magnify-link-size_and_feather = Size and Feather
effect-magnify-shape = Shape
effect-magnify-shape-circle = Circle
effect-magnify-shape-square = Square
effect-magnify-feather = Feather
effect-magnify-opacity = Opacity
effect-magnify-blend = Blending Mode
effect-magnify-blend-normal = Normal
effect-magnify-blend-darken = Darken
effect-magnify-blend-multiply = Multiply
effect-magnify-blend-color_burn = Color Burn
effect-magnify-blend-linear_burn = Linear Burn
effect-magnify-blend-darker_color = Darker Color
effect-magnify-blend-add = Add
effect-magnify-blend-lighten = Lighten
effect-magnify-blend-screen = Screen
effect-magnify-blend-color_dodge = Color Dodge
effect-magnify-blend-lighter_color = Lighter Color
effect-magnify-blend-overlay = Overlay
effect-magnify-blend-soft_light = Soft Light
effect-magnify-blend-hard_light = Hard Light
effect-magnify-blend-linear_light = Linear Light
effect-magnify-blend-vivid_light = Vivid Light
effect-magnify-blend-pin_light = Pin Light
effect-magnify-blend-hard_mix = Hard Mix
effect-magnify-blend-difference = Difference
effect-magnify-blend-exclusion = Exclusion
effect-magnify-blend-subtract = Subtract
effect-magnify-blend-divide = Divide
effect-magnify-blend-hue = Hue
effect-magnify-blend-saturation = Saturation
effect-magnify-blend-color = Color
effect-magnify-blend-luminosity = Luminosity

effect-polar = Polar Coordinates
effect-polar-kind = Conversion
effect-polar-kind-to_disc = Layer to Disc
effect-polar-kind-to_flat = Disc to Layer
effect-polar-amount = Amount

effect-ripple = Ripple
effect-ripple-center = Centre
effect-ripple-radius = Radius
effect-ripple-kind = Type
effect-ripple-kind-straight = Straight
effect-ripple-kind-round = With a Swirl
effect-ripple-width = Wave Width
effect-ripple-height = Wave Height
effect-ripple-phase = Phase

# For film from a camera that takes a picture row by row: what moves leans over.
effect-rolling_shutter = Rolling Shutter Correction
effect-rolling_shutter-rate = Time from First to Last Row
effect-rolling_shutter-scan = Last Row Is
effect-rolling_shutter-scan-down = At the Bottom
effect-rolling_shutter-scan-up = At the Top
effect-rolling_shutter-scan-right = On the Right
effect-rolling_shutter-scan-left = On the Left
effect-rolling_shutter-method = Go By
effect-rolling_shutter-method-camera = Camera Motion
effect-rolling_shutter-method-pixels = Motion of Each Pixel
effect-rolling_shutter-fill = Fill the Edges

effect-spherize = Spherize
effect-spherize-center = Centre
effect-spherize-radius = Radius
effect-spherize-amount = Amount

effect-turbulent_displace = Turbulent Displace
effect-turbulent_displace-kind = Type
effect-turbulent_displace-kind-turbulent = Turbulent
effect-turbulent_displace-kind-twist = Twist
effect-turbulent_displace-kind-bulge = Bulge
effect-turbulent_displace-kind-horizontal = Horizontal
effect-turbulent_displace-kind-vertical = Vertical
effect-turbulent_displace-amount = Amount
effect-turbulent_displace-size = Size
effect-turbulent_displace-offset = Offset
effect-turbulent_displace-complexity = Complexity
effect-turbulent_displace-evolution = Evolution
effect-turbulent_displace-seed = Random Seed
effect-turbulent_displace-pin = Edges That Stay
effect-turbulent_displace-pin-none = None
effect-turbulent_displace-pin-all = All
effect-turbulent_displace-pin-sides = Left and Right
effect-turbulent_displace-pin-top_bottom = Top and Bottom
effect-turbulent_displace-pin-left = Left
effect-turbulent_displace-pin-top = Top
effect-turbulent_displace-pin-right = Right
effect-turbulent_displace-pin-bottom = Bottom

effect-twirl = Twirl
effect-twirl-center = Centre
effect-twirl-radius = Radius
effect-twirl-angle = Angle

effect-wave = Wave
effect-wave-kind = Type
effect-wave-kind-sine = Sine
effect-wave-kind-triangle = Triangle
effect-wave-kind-square = Square
effect-wave-kind-sawtooth = Sawtooth
effect-wave-kind-circles = Half Circles
effect-wave-kind-noise = Random
effect-wave-height = Wave Height
effect-wave-width = Wave Width
effect-wave-direction = Direction
effect-wave-phase = Phase
effect-wave-pin = Edges That Stay
effect-wave-pin-none = None
effect-wave-pin-all = All
effect-wave-pin-sides = Left and Right
effect-wave-pin-top_bottom = Top and Bottom
effect-wave-pin-left = Left
effect-wave-pin-top = Top
effect-wave-pin-right = Right
effect-wave-pin-bottom = Bottom

effect-beam = Beam
effect-beam-start = Start
effect-beam-end = End
effect-beam-length = Length
effect-beam-time = Time
effect-beam-start_width = Width at the Start
effect-beam-end_width = Width at the End
effect-beam-softness = Softness
effect-beam-inside = Inside Colour
effect-beam-outside = Edge Colour
effect-beam-blend = Drawn
effect-beam-blend-over = Over the Layer
effect-beam-blend-inside = Where the Layer Is
effect-beam-blend-alone = Without the Layer
effect-beam-amount = Amount

effect-cells = Cells
effect-cells-kind = Type
effect-cells-kind-bubbles = Bubbles
effect-cells-kind-borders = Borders
effect-cells-kind-plates = Plates
effect-cells-size = Size
effect-cells-offset = Offset
effect-cells-disorder = Disorder
effect-cells-contrast = Contrast
effect-cells-invert = Invert
effect-cells-evolution = Evolution
effect-cells-seed = Random Seed
effect-cells-dark = Dark Colour
effect-cells-bright = Bright Colour
effect-cells-blend = Drawn
effect-cells-blend-over = Over the Layer
effect-cells-blend-inside = Where the Layer Is
effect-cells-blend-alone = Without the Layer
effect-cells-amount = Amount

effect-checkerboard = Checkerboard
effect-checkerboard-anchor = Anchor
effect-checkerboard-width = Cell Width
effect-checkerboard-height = Cell Height
effect-checkerboard-color = Colour
effect-checkerboard-blend = Drawn
effect-checkerboard-blend-over = Over the Layer
effect-checkerboard-blend-inside = Where the Layer Is
effect-checkerboard-blend-alone = Without the Layer
effect-checkerboard-amount = Amount

effect-ellipse = Ellipse
effect-ellipse-center = Centre
effect-ellipse-width = Width
effect-ellipse-height = Height
effect-ellipse-thickness = Ring Thickness
effect-ellipse-feather = Feather
effect-ellipse-invert = Invert
effect-ellipse-color = Colour
effect-ellipse-blend = Drawn
effect-ellipse-blend-over = Over the Layer
effect-ellipse-blend-inside = Where the Layer Is
effect-ellipse-blend-alone = Without the Layer
effect-ellipse-amount = Amount

effect-grid = Grid
effect-grid-anchor = Anchor
effect-grid-width = Cell Width
effect-grid-height = Cell Height
effect-grid-border = Line Width
effect-grid-color = Colour
effect-grid-blend = Drawn
effect-grid-blend-over = Over the Layer
effect-grid-blend-inside = Where the Layer Is
effect-grid-blend-alone = Without the Layer
effect-grid-amount = Amount

effect-lens_flare = Lens Flare
effect-lens_flare-light = Light
effect-lens_flare-size = Size
effect-lens_flare-brightness = Brightness
effect-lens_flare-color = Colour
effect-lens_flare-rays = Rays
effect-lens_flare-turn = Turn of the Rays
effect-lens_flare-ghosts = Reflections
effect-lens_flare-blend = Mode
effect-lens_flare-blend-add = Add
effect-lens_flare-blend-screen = Screen
effect-lens_flare-blend-alone = Without the Layer

effect-lightning = Lightning
effect-lightning-start = Start
effect-lightning-end = End
effect-lightning-amplitude = Amplitude
effect-lightning-detail = Detail
effect-lightning-branches = Branches
effect-lightning-width = Width
effect-lightning-glow = Glow Radius
effect-lightning-core = Core Colour
effect-lightning-color = Glow Colour
effect-lightning-evolution = Evolution
effect-lightning-seed = Random Seed
effect-lightning-blend = Drawn
effect-lightning-blend-over = Over the Layer
effect-lightning-blend-inside = Where the Layer Is
effect-lightning-blend-alone = Without the Layer
effect-lightning-amount = Amount

effect-mask_stroke = Mask Stroke
effect-mask_stroke-mask = Mask
effect-mask_stroke-in_turn = One Mask after Another
effect-mask_stroke-color = Colour
effect-mask_stroke-width = Width
effect-mask_stroke-softness = Softness
effect-mask_stroke-spacing = Spacing of Dabs
effect-mask_stroke-start = Start
effect-mask_stroke-end = End
effect-mask_stroke-blend = Drawn
effect-mask_stroke-blend-over = Over the Layer
effect-mask_stroke-blend-inside = Where the Layer Is
effect-mask_stroke-blend-alone = Without the Layer
effect-mask_stroke-blend-reveal = Reveals the Layer
effect-mask_stroke-amount = Amount

# Sound as a picture: how strong each pitch is, and the wave.
effect-sound_spectrum = Sound Spectrum
effect-sound_spectrum-sound = Sound of
effect-sound_spectrum-channel = Channel
effect-sound_spectrum-channel-both = Both
effect-sound_spectrum-channel-left = Left
effect-sound_spectrum-channel-right = Right
effect-sound_spectrum-start = Start
effect-sound_spectrum-end = End
effect-sound_spectrum-form = Shape
effect-sound_spectrum-form-line = Line
effect-sound_spectrum-form-circle = Circle around the Start
effect-sound_spectrum-form-mask = Along a Mask
effect-sound_spectrum-mask = Mask
effect-sound_spectrum-style = Style
effect-sound_spectrum-style-bars = Bars
effect-sound_spectrum-style-line = Line
effect-sound_spectrum-style-dots = Dots
effect-sound_spectrum-side = Side
effect-sound_spectrum-side-both = Both
effect-sound_spectrum-side-above = Above
effect-sound_spectrum-side-below = Below
effect-sound_spectrum-bars = Number of Bars
effect-sound_spectrum-low = Lowest Frequency, Hz
effect-sound_spectrum-high = Highest Frequency, Hz
effect-sound_spectrum-scale = Frequencies Spread
effect-sound_spectrum-scale-octaves = By Octaves
effect-sound_spectrum-scale-hertz = Evenly in Hertz
effect-sound_spectrum-range = Quietest Level, dB below Full
effect-sound_spectrum-window = Averaged over, ms
effect-sound_spectrum-height = Height
effect-sound_spectrum-thickness = Thickness
effect-sound_spectrum-softness = Softness
effect-sound_spectrum-color = Color
effect-sound_spectrum-blend = Drawn
effect-sound_spectrum-blend-over = Over the Layer
effect-sound_spectrum-blend-inside = Where the Layer Is
effect-sound_spectrum-blend-alone = Without the Layer
effect-sound_spectrum-amount = Amount
effect-sound_spectrum-color_end = Color at Full Height

effect-sound_wave = Sound Wave
effect-sound_wave-sound = Sound of
effect-sound_wave-channel = Channel
effect-sound_wave-channel-both = Both
effect-sound_wave-channel-left = Left
effect-sound_wave-channel-right = Right
effect-sound_wave-start = Start
effect-sound_wave-end = End
effect-sound_wave-form = Shape
effect-sound_wave-form-line = Line
effect-sound_wave-form-circle = Circle around the Start
effect-sound_wave-form-mask = Along a Mask
effect-sound_wave-mask = Mask
effect-sound_wave-style = Style
effect-sound_wave-style-bars = Bars
effect-sound_wave-style-line = Line
effect-sound_wave-style-dots = Dots
effect-sound_wave-points = Number of Points
effect-sound_wave-window = Length Shown, ms
effect-sound_wave-height = Height
effect-sound_wave-thickness = Thickness
effect-sound_wave-softness = Softness
effect-sound_wave-color = Color
effect-sound_wave-blend = Drawn
effect-sound_wave-blend-over = Over the Layer
effect-sound_wave-blend-inside = Where the Layer Is
effect-sound_wave-blend-alone = Without the Layer
effect-sound_wave-amount = Amount

effect-color_key = Colour Key
effect-color_key-color = Colour
effect-color_key-tolerance = Tolerance
effect-color_key-softness = Softness
effect-color_key-invert = Keep Only This Colour
effect-color_key-shift = Move Edge
effect-color_key-edge_softness = Edge Softness
effect-color_key-sides = Leave the Sides of the Layer
effect-color_key-view = Show
effect-color_key-view-result = Result
effect-color_key-view-matte = What Is Kept

effect-cryptomatte = Matte From Objects
effect-cryptomatte-layer = Layer With Objects (None: This One)
effect-cryptomatte-group = Group
effect-cryptomatte-objects = Objects
effect-cryptomatte-invert = Invert
effect-cryptomatte-view = Show
effect-cryptomatte-view-result = Result
effect-cryptomatte-view-matte = What Is Kept
effect-cryptomatte-view-colours = All Objects in Colours

effect-difference_key = Difference Key
effect-difference_key-map = Compare With
effect-difference_key-place = Placement
effect-difference_key-place-stretched = Stretched over the Layer
effect-difference_key-place-in_place = In Its Place
effect-difference_key-tolerance = Tolerance
effect-difference_key-softness = Softness
effect-difference_key-invert = Keep What Is Alike
effect-difference_key-shift = Move Edge
effect-difference_key-edge_softness = Edge Softness
effect-difference_key-sides = Leave the Sides of the Layer
effect-difference_key-view = Show
effect-difference_key-view-result = Result
effect-difference_key-view-matte = What Is Kept

effect-luma_key = Brightness Key
effect-luma_key-channel = By
effect-luma_key-channel-lightness = Brightness
effect-luma_key-channel-red = Red
effect-luma_key-channel-green = Green
effect-luma_key-channel-blue = Blue
effect-luma_key-low = Keep From
effect-luma_key-low_softness = Softness Below
effect-luma_key-high = Keep Up To
effect-luma_key-high_softness = Softness Above
effect-luma_key-invert = Invert
effect-luma_key-shift = Move Edge
effect-luma_key-edge_softness = Edge Softness
effect-luma_key-sides = Leave the Sides of the Layer
effect-luma_key-view = Show
effect-luma_key-view-result = Result
effect-luma_key-view-matte = What Is Kept

effect-range_key = Colour Range Key
effect-range_key-hue = Hue
effect-range_key-hue_width = Hue Range
effect-range_key-saturation_low = Saturation From
effect-range_key-saturation_high = Saturation To
effect-range_key-brightness_low = Brightness From
effect-range_key-brightness_high = Brightness To
effect-range_key-softness = Softness
effect-range_key-invert = Keep Only This Range
effect-range_key-shift = Move Edge
effect-range_key-edge_softness = Edge Softness
effect-range_key-sides = Leave the Sides of the Layer
effect-range_key-view = Show
effect-range_key-view-result = Result
effect-range_key-view-matte = What Is Kept

effect-screen_key = Green Screen Key
effect-screen_key-color = Screen Colour
effect-screen_key-protect = Protect Other Colours
effect-screen_key-gain = Strength
effect-screen_key-edge = Edge Width
effect-screen_key-clip_black = Clear Below
effect-screen_key-clip_white = Solid Above
effect-screen_key-shift = Move Edge
effect-screen_key-edge_softness = Edge Softness
effect-screen_key-sides = Leave the Sides of the Layer
effect-screen_key-view = Show
effect-screen_key-view-result = Result
effect-screen_key-view-matte = What Is Kept

effect-spill = Spill Removal
effect-spill-color = Screen Colour
effect-spill-amount = Amount
effect-spill-protect = Protect Other Colours
effect-spill-keep_light = Keep the Brightness
effect-spill-tint = Colour of the Light

effect-fractal_noise = Fractal Noise
effect-fractal_noise-kind = Type
effect-fractal_noise-kind-basic = Basic
effect-fractal_noise-kind-turbulent = Turbulent
effect-fractal_noise-kind-ridged = Ridged
effect-fractal_noise-invert = Invert
effect-fractal_noise-contrast = Contrast
effect-fractal_noise-brightness = Brightness
effect-fractal_noise-size = Size
effect-fractal_noise-stretch = Stretch
effect-fractal_noise-rotation = Rotation
effect-fractal_noise-offset = Offset
effect-fractal_noise-complexity = Complexity
effect-fractal_noise-influence = Detail Strength
effect-fractal_noise-detail = Detail Size
effect-fractal_noise-evolution = Evolution
effect-fractal_noise-cycle = Loop, Turns
effect-fractal_noise-seed = Random Seed
effect-fractal_noise-amount = Amount

effect-dust_and_scratches = Dust & Scratches
effect-dust_and_scratches-radius = Radius
effect-dust_and_scratches-threshold = Threshold

effect-grain = Add Grain
effect-grain-amount = Amount
effect-grain-size = Size
effect-grain-color = Color
effect-grain-shadows = Shadows
effect-grain-midtones = Midtones
effect-grain-highlights = Highlights
effect-grain-moves = New in Every Frame
effect-grain-seed = Random Seed

effect-match_grain = Match Grain
effect-match_grain-like = Grain Like
effect-match_grain-place = Position
effect-match_grain-place-stretched = Stretched to Fit
effect-match_grain-place-in_place = As in Composition
effect-match_grain-amount = Amount
effect-match_grain-color = Color
effect-match_grain-moves = New in Every Frame
effect-match_grain-seed = Random Seed

effect-median = Median
effect-median-radius = Radius
effect-median-alpha = Alpha Too

effect-noise = Noise
effect-noise-amount = Amount
effect-noise-kind = Type
effect-noise-kind-even = Uniform
effect-noise-kind-bell = Gaussian
effect-noise-color = Color
effect-noise-moves = New in Every Frame
effect-noise-seed = Random Seed

effect-remove_grain = Remove Grain
effect-remove_grain-amount = Brightness Grain
effect-remove_grain-color = Color Grain
effect-remove_grain-frames = Use Neighboring Frames
effect-remove_grain-view = View
effect-remove_grain-view-result = Result
effect-remove_grain-view-grain = What Is Removed

effects-no-layer = None
effects-no-objects = No Objects in the File
effects-this-layer = This Layer
effects-all-masks = All Masks
effects-no-mask = No Mask
effects-no-masks = No Masks Yet
effects-mask-gone = Deleted Mask
effects-is-on = On
effects-off = Off
effects-names-hint = One in each line

effect-angle_control = Angle Control
effect-angle_control-angle = Angle

effect-checkbox_control = Checkbox Control
effect-checkbox_control-checkbox = Checkbox

effect-color_control = Colour Control
effect-color_control-color = Colour

effect-dropdown_menu_control = Menu Control
effect-dropdown_menu_control-menu = Menu
effect-dropdown_menu_control-items = Items

effect-layer_control = Layer Control
effect-layer_control-layer = Layer

effect-point_control = Point Control
effect-point_control-point = Point

effect-slider_control = Slider Control
effect-slider_control-slider = Slider

effect-channels = Swap Channels
effect-channels-red = Red From
effect-channels-red-red = Red
effect-channels-red-green = Green
effect-channels-red-blue = Blue
effect-channels-red-alpha = Opacity
effect-channels-red-lightness = Brightness
effect-channels-red-other_red = Red of the Other
effect-channels-red-other_green = Green of the Other
effect-channels-red-other_blue = Blue of the Other
effect-channels-red-other_alpha = Opacity of the Other
effect-channels-red-other_lightness = Brightness of the Other
effect-channels-red-full = All
effect-channels-red-none = Nothing
effect-channels-green = Green From
effect-channels-green-red = Red
effect-channels-green-green = Green
effect-channels-green-blue = Blue
effect-channels-green-alpha = Opacity
effect-channels-green-lightness = Brightness
effect-channels-green-other_red = Red of the Other
effect-channels-green-other_green = Green of the Other
effect-channels-green-other_blue = Blue of the Other
effect-channels-green-other_alpha = Opacity of the Other
effect-channels-green-other_lightness = Brightness of the Other
effect-channels-green-full = All
effect-channels-green-none = Nothing
effect-channels-blue = Blue From
effect-channels-blue-red = Red
effect-channels-blue-green = Green
effect-channels-blue-blue = Blue
effect-channels-blue-alpha = Opacity
effect-channels-blue-lightness = Brightness
effect-channels-blue-other_red = Red of the Other
effect-channels-blue-other_green = Green of the Other
effect-channels-blue-other_blue = Blue of the Other
effect-channels-blue-other_alpha = Opacity of the Other
effect-channels-blue-other_lightness = Brightness of the Other
effect-channels-blue-full = All
effect-channels-blue-none = Nothing
effect-channels-alpha = Opacity From
effect-channels-alpha-red = Red
effect-channels-alpha-green = Green
effect-channels-alpha-blue = Blue
effect-channels-alpha-alpha = Opacity
effect-channels-alpha-lightness = Brightness
effect-channels-alpha-other_red = Red of the Other
effect-channels-alpha-other_green = Green of the Other
effect-channels-alpha-other_blue = Blue of the Other
effect-channels-alpha-other_alpha = Opacity of the Other
effect-channels-alpha-other_lightness = Brightness of the Other
effect-channels-alpha-full = All
effect-channels-alpha-none = Nothing
effect-channels-map = Other Layer
effect-channels-place = Place of the Layer
effect-channels-place-stretched = Stretched over the Layer
effect-channels-place-in_place = In Its Place

effect-channel_space = Channels as Hue or Brightness
effect-channel_space-space = Channels Become
effect-channel_space-space-hsl = Hue, Saturation, Lightness
effect-channel_space-space-hsv = Hue, Saturation, Value
effect-channel_space-space-yuv = YUV
effect-channel_space-back = Back to Red, Green, Blue

effect-invert = Invert
effect-invert-channel = Channel
effect-invert-channel-rgb = All Colours
effect-invert-channel-red = Red
effect-invert-channel-green = Green
effect-invert-channel-blue = Blue
effect-invert-channel-alpha = Opacity
effect-invert-channel-lightness = Lightness
effect-invert-amount = Amount

effect-layer_matte = Matte From a Layer
effect-layer_matte-map = Layer (None: This One)
effect-layer_matte-place = Place of the Layer
effect-layer_matte-place-stretched = Stretched over the Layer
effect-layer_matte-place-in_place = In Its Place
effect-layer_matte-channel = Matte From
effect-layer_matte-channel-alpha = Opacity
effect-layer_matte-channel-lightness = Brightness
effect-layer_matte-channel-red = Red
effect-layer_matte-channel-green = Green
effect-layer_matte-channel-blue = Blue
effect-layer_matte-invert = Other Way Round
effect-layer_matte-keep_own = Keep What Is Transparent

effect-unmult = Remove Black
effect-unmult-black = Black Up To

effect-matte_clean = Clean Matte
effect-matte_clean-clip_black = Transparent Up To
effect-matte_clean-clip_white = Opaque From
effect-matte_clean-specks = Remove Specks Up To
effect-matte_clean-holes = Fill Holes Up To
effect-matte_clean-view = Show
effect-matte_clean-view-result = Result
effect-matte_clean-view-matte = Matte

effect-matte_edge = Matte Edge
effect-matte_edge-shift = Move Edge
effect-matte_edge-softness = Softness
effect-matte_edge-second_shift = Then Move It Again
effect-matte_edge-sides = Leave the Sides of the Layer
effect-matte_edge-view = Show
effect-matte_edge-view-result = Result
effect-matte_edge-view-matte = Matte

effect-matte_steady = Steady Matte
effect-matte_steady-frames = Frames to Each Side
effect-matte_steady-amount = Amount
effect-matte_steady-limit = Largest Tremble
effect-matte_steady-view = Show
effect-matte_steady-view-result = Result
effect-matte_steady-view-matte = Matte

# Echoes come after the layer, or before it if the seconds are negative.
effect-echo = Echo
effect-echo-delay = Seconds Between Echoes
effect-echo-count = Number of Echoes
effect-echo-strength = Strength of the First
effect-echo-fade = Each Is Weaker By
effect-echo-mode = How They Are Laid
effect-echo-mode-behind = Behind the Layer
effect-echo-mode-in_front = In Front of the Layer
effect-echo-mode-add = Added
effect-echo-mode-screen = Screen
effect-echo-mode-lighter = The Lighter One
effect-echo-mode-darker = The Darker One
effect-echo-mode-average = Average

# Choppy movement: fewer pictures a second than the composition has.
# For film that was shot with a short exposure, or drawn.
effect-motion_trail = Motion Blur from the Picture
effect-motion_trail-shutter = Shutter Angle

effect-posterize_time = Posterize Time
effect-posterize_time-rate = Pictures a Second

effect-time_displacement = Time Displacement
effect-time_displacement-map = Map Layer (None: This One)
effect-time_displacement-place = Map Placement
effect-time_displacement-place-stretched = Stretched over the Layer
effect-time_displacement-place-in_place = In Its Place
effect-time_displacement-time = Seconds for Black and White
effect-time_displacement-steps = Moments a Second
effect-time_displacement-mix = Blend Between Moments
