# SPDX-License-Identifier: GPL-3.0-only
# Effects: effect-<effect> is its name, effect-<effect>-<parameter> that of a parameter, and
# with -<item> after it that of a choice in a menu.

effects-category-blur = धुंधलापन और तीक्ष्णता
effects-category-channel = चैनल
effects-category-color = रंग
effects-category-control = एक्सप्रेशन कंट्रोल
effects-category-distort = विकृति
effects-category-generate = निर्माण
effects-category-key = कीइंग
effects-category-noise = नॉइज़ और ग्रेन
effects-category-stylize = शैली
effects-category-time = समय
effects-category-transition = ट्रांज़िशन

effects-search = प्रभाव और प्रीसेट खोजें
effects-presets = मेरे प्रीसेट
effects-apply = चुनी गई लेयर पर लगाएँ
effects-add = प्रभाव जोड़ें
effects-on = प्रभाव चालू है
pick-color = तस्वीर से रंग लें
pick-objects = तस्वीर में वस्तुएँ चुनें
effects-reset = रीसेट करें
effects-pick-layer = प्रभाव लगाने के लिए चित्र वाली लेयर चुनें
effects-none = कोई प्रभाव नहीं
effects-none-hint = यहाँ खींचकर लाएँ या प्लस से जोड़ें
effects-no-picture = इस लेयर में बदलने के लिए कोई चित्र नहीं है, पर इसमें एक्सप्रेशन के कंट्रोल हो सकते हैं
effects-only-sound = यह लेयर सिर्फ़ सुनाई देती है। इसे देखने के लिए “निर्माण” से “ध्वनि स्पेक्ट्रम” या “ध्वनि तरंग” जोड़ें, या एक्सप्रेशन के कंट्रोल जोड़ें
effects-locked = लेयर लॉक है
effects-unknown = प्रोग्राम के इस संस्करण में यह प्रभाव नहीं है। प्रोजेक्ट में यह वैसा ही रहेगा
effects-preset-title = प्रीसेट सहेजें
effects-preset-replaces = इस नाम के प्रीसेट को बदल देगा
effects-preset-saved = प्रीसेट सहेजा गया: { $name }
effects-preset-failed = प्रीसेट बदला नहीं जा सका: { $why }
effects-delete-preset = प्रीसेट मिटाएँ
effects-delete-for-good = हमेशा के लिए मिटाएँ
effects-broken-presets = { $n ->
    [one] { $n } प्रीसेट फ़ाइल पढ़ी नहीं जा सकती
   *[other] { $n } प्रीसेट फ़ाइलें पढ़ी नहीं जा सकतीं
}

curve-add = बिंदु जोड़ें
curve-point = बिंदु { $n }
curve-input = इनपुट
curve-output = आउटपुट
curve-delete = बिंदु मिटाएँ
curve-straight = सीधा करें

table-choose = फ़ाइल चुनें…
table-missing = { $file } नहीं मिली, प्रभाव कुछ नहीं बदलता
table-unreadable = { $file } को LUT के रूप में पढ़ा नहीं जा सका, प्रभाव कुछ नहीं बदलता

effect-box_blur = बॉक्स ब्लर
effect-box_blur-radius = त्रिज्या
effect-box_blur-iterations = दोहराव
effect-box_blur-directions = दिशाएँ
effect-box_blur-directions-both = दोनों
effect-box_blur-directions-across = क्षैतिज
effect-box_blur-directions-down = लंबवत
effect-box_blur-keep_shape = रूपरेखा रखें

effect-channel_blur = चैनल ब्लर
effect-channel_blur-red = लाल त्रिज्या
effect-channel_blur-green = हरी त्रिज्या
effect-channel_blur-blue = नीली त्रिज्या
effect-channel_blur-alpha = अपारदर्शिता त्रिज्या
effect-channel_blur-directions = दिशाएँ
effect-channel_blur-directions-both = दोनों
effect-channel_blur-directions-across = क्षैतिज
effect-channel_blur-directions-down = लंबवत

effect-directional_blur = दिशात्मक धुंधलापन
effect-directional_blur-direction = दिशा
effect-directional_blur-length = लंबाई

effect-gaussian_blur = गॉसियन धुंधलापन
effect-gaussian_blur-radius = त्रिज्या
effect-gaussian_blur-directions = दिशाएँ
effect-gaussian_blur-directions-both = दोनों
effect-gaussian_blur-directions-across = क्षैतिज
effect-gaussian_blur-directions-down = लंबवत
effect-gaussian_blur-keep_shape = रूपरेखा रखें

effect-lens_blur = लेंस धुंधलापन
effect-lens_blur-radius = त्रिज्या
effect-lens_blur-shape = आइरिस का आकार
effect-lens_blur-shape-circle = वृत्त
effect-lens_blur-shape-three = 3 ब्लेड
effect-lens_blur-shape-four = 4 ब्लेड
effect-lens_blur-shape-five = 5 ब्लेड
effect-lens_blur-shape-six = 6 ब्लेड
effect-lens_blur-shape-seven = 7 ब्लेड
effect-lens_blur-shape-eight = 8 ब्लेड
effect-lens_blur-rotation = घुमाव
effect-lens_blur-roundness = गोलाई
effect-lens_blur-highlights = हाइलाइट तीव्रता
effect-lens_blur-threshold = हाइलाइट सीमा
effect-lens_blur-map = गहराई का मानचित्र
effect-lens_blur-place = मैप की जगह
effect-lens_blur-place-stretched = लेयर पर फैला हुआ
effect-lens_blur-place-in_place = अपनी जगह पर
effect-lens_blur-focus = फ़ोकस की गहराई

effect-map_blur = मैप से धुंधलापन
effect-map_blur-radius = त्रिज्या
effect-map_blur-map = मैप लेयर
effect-map_blur-place = मैप की जगह
effect-map_blur-place-stretched = लेयर पर फैला हुआ
effect-map_blur-place-in_place = अपनी जगह पर
effect-map_blur-invert = गहरा हिस्सा धुंधला

effect-sharpen = तीक्ष्णता
effect-sharpen-amount = मात्रा
effect-sharpen-radius = त्रिज्या
effect-sharpen-threshold = सीमा

effect-spin_blur = घूमता धुंधलापन
effect-spin_blur-center = केंद्र
effect-spin_blur-angle = कोण

effect-surface_blur = किनारे बचाने वाला ब्लर
effect-surface_blur-radius = त्रिज्या
effect-surface_blur-threshold = सीमा
effect-surface_blur-view = दृश्य
effect-surface_blur-view-picture = चित्र
effect-surface_blur-view-edges = किनारे
effect-surface_blur-view-both = चित्र पर किनारे

effect-zoom_blur = ज़ूम धुंधलापन
effect-zoom_blur-center = केंद्र
effect-zoom_blur-amount = मात्रा

effect-color_balance = रंग संतुलन
effect-color_balance-shadow_red = छाया: लाल
effect-color_balance-shadow_green = छाया: हरा
effect-color_balance-shadow_blue = छाया: नीला
effect-color_balance-middle_red = मध्यम: लाल
effect-color_balance-middle_green = मध्यम: हरा
effect-color_balance-middle_blue = मध्यम: नीला
effect-color_balance-light_red = हाइलाइट: लाल
effect-color_balance-light_green = हाइलाइट: हरा
effect-color_balance-light_blue = हाइलाइट: नीला
effect-color_balance-keep_light = ज्योति बनाए रखें

effect-curves = कर्व
effect-curves-all = सभी रंग
effect-curves-red = लाल
effect-curves-green = हरा
effect-curves-blue = नीला
effect-curves-alpha = अल्फ़ा

effect-exposure = एक्सपोज़र
effect-exposure-stops = स्टॉप
effect-exposure-offset = ऑफ़सेट
effect-exposure-gamma = गामा

effect-hue_saturation = रंगत/संतृप्ति
effect-hue_saturation-range = रंग
effect-hue_saturation-range-all = सभी
effect-hue_saturation-range-reds = लाल रंग
effect-hue_saturation-range-yellows = पीले रंग
effect-hue_saturation-range-greens = हरे रंग
effect-hue_saturation-range-cyans = सियान रंग
effect-hue_saturation-range-blues = नीले रंग
effect-hue_saturation-range-magentas = मैजेंटा रंग
effect-hue_saturation-hue = रंगत
effect-hue_saturation-saturation = संतृप्ति
effect-hue_saturation-lightness = हल्कापन
effect-hue_saturation-colorize = रंग चढ़ाएँ

effect-levels = लेवल
effect-levels-channel = चैनल
effect-levels-channel-all = सभी रंग
effect-levels-channel-red = लाल
effect-levels-channel-green = हरा
effect-levels-channel-blue = नीला
effect-levels-channel-alpha = अल्फ़ा
effect-levels-black = इनपुट काला
effect-levels-white = इनपुट सफ़ेद
effect-levels-gamma = गामा
effect-levels-out_black = आउटपुट काला
effect-levels-out_white = आउटपुट सफ़ेद
effect-levels-clip_black = काला काटें
effect-levels-clip_white = सफ़ेद काटें

effect-lut = LUT लगाएँ
effect-lut-file = फ़ाइल
effect-lut-amount = मात्रा

effect-photo_filter = फ़ोटो फ़िल्टर
effect-photo_filter-color = रंग
effect-photo_filter-density = घनत्व
effect-photo_filter-keep_light = ज्योति बनाए रखें

effect-tint = टिंट
effect-tint-black = काला बन जाए
effect-tint-white = सफ़ेद बन जाए
effect-tint-amount = मात्रा

effect-tritone = ट्राइटोन
effect-tritone-shadows = छाया
effect-tritone-middle = मध्यम टोन
effect-tritone-highlights = हाइलाइट
effect-tritone-amount = मात्रा

effect-fill = भराव
effect-fill-color = रंग
effect-fill-amount = मात्रा

effect-four_colors = 4 रंगों का ग्रेडिएंट
effect-four_colors-point_1 = बिंदु 1
effect-four_colors-color_1 = रंग 1
effect-four_colors-point_2 = बिंदु 2
effect-four_colors-color_2 = रंग 2
effect-four_colors-point_3 = बिंदु 3
effect-four_colors-color_3 = रंग 3
effect-four_colors-point_4 = बिंदु 4
effect-four_colors-color_4 = रंग 4
effect-four_colors-softness = कोमलता
effect-four_colors-scatter = बिखराव
effect-four_colors-amount = मात्रा

effect-gradient = ग्रेडिएंट
effect-gradient-start = शुरुआत
effect-gradient-start_color = शुरुआती रंग
effect-gradient-end = अंत
effect-gradient-end_color = अंतिम रंग
effect-gradient-shape = आकार
effect-gradient-shape-linear = रैखिक ग्रेडिएंट
effect-gradient-shape-radial = गोलाकार ग्रेडिएंट
effect-gradient-scatter = बिखराव
effect-gradient-amount = मात्रा

effect-drop_shadow = ड्रॉप शैडो
effect-drop_shadow-color = रंग
effect-drop_shadow-opacity = अपारदर्शिता
effect-drop_shadow-direction = दिशा
effect-drop_shadow-distance = दूरी
effect-drop_shadow-softness = कोमलता
effect-drop_shadow-only = केवल छाया

effect-glow = चमक
effect-glow-threshold = सीमा
effect-glow-radius = त्रिज्या
effect-glow-intensity = तीव्रता
effect-glow-colors = रंग कहाँ से
effect-glow-colors-own = लेयर के
effect-glow-colors-chosen = चुना हुआ
effect-glow-color = रंग
effect-glow-mode = मोड
effect-glow-mode-add = जोड़ें
effect-glow-mode-screen = स्क्रीन
effect-glow-only = केवल चमक

effect-mirror = दर्पण
effect-mirror-center = केंद्र
effect-mirror-angle = कोण

effect-offset = ऑफ़सेट
effect-offset-center = नया केंद्र
effect-offset-original = मूल से मिश्रण

effect-gradient_wipe = ग्रेडिएंट वाइप
effect-gradient_wipe-completion = पूर्णता
effect-gradient_wipe-softness = कोमलता
effect-gradient_wipe-invert = पहले उजले भाग
effect-gradient_wipe-map = मैप लेयर
effect-gradient_wipe-place = मैप की जगह
effect-gradient_wipe-place-stretched = लेयर पर फैला हुआ
effect-gradient_wipe-place-in_place = अपनी जगह पर

effect-linear_wipe = रैखिक वाइप
effect-linear_wipe-completion = पूर्णता
effect-linear_wipe-angle = दिशा
effect-linear_wipe-feather = फ़ेदर

effect-radial_wipe = गोलाकार वाइप
effect-radial_wipe-completion = पूर्णता
effect-radial_wipe-start = आरंभिक कोण
effect-radial_wipe-center = केंद्र
effect-radial_wipe-way = घूमने की दिशा
effect-radial_wipe-way-clockwise = घड़ी की दिशा में
effect-radial_wipe-way-counterclockwise = घड़ी की उलटी दिशा में
effect-radial_wipe-way-both = दोनों ओर
effect-radial_wipe-feather = फ़ेदर

effect-motion_tile = टाइल
effect-motion_tile-center = टाइल का केंद्र
effect-motion_tile-tile_width = टाइल की चौड़ाई
effect-motion_tile-tile_height = टाइल की ऊँचाई
effect-motion_tile-output_width = आउटपुट चौड़ाई
effect-motion_tile-output_height = आउटपुट ऊँचाई
effect-motion_tile-mirror = दर्पण किनारे
effect-motion_tile-phase = चरण
effect-motion_tile-rows = पंक्ति खिसकाएँ

effect-transform = रूपांतरण
effect-transform-anchor = ऐंकर बिंदु
effect-transform-position = स्थिति
effect-transform-uniform = समानुपातिक
effect-transform-scale = पैमाना
effect-transform-scale_width = चौड़ाई पैमाना
effect-transform-skew = तिरछापन
effect-transform-skew_axis = तिरछेपन की धुरी
effect-transform-rotation = घुमाव
effect-transform-opacity = अपारदर्शिता

effect-bend = मोड़
effect-bend-kind = आकृति
effect-bend-kind-arc = चाप
effect-bend-kind-arc_lower = निचला किनारा
effect-bend-kind-arc_upper = ऊपरी किनारा
effect-bend-kind-arch = मेहराब
effect-bend-kind-bulge = पीपा
effect-bend-kind-flag = झंडा
effect-bend-kind-wave = भीतरी लहर
effect-bend-kind-fish = मछली
effect-bend-kind-rise = चढ़ाव
effect-bend-kind-inflate = फुलाएँ
effect-bend-kind-squeeze = दबाएँ
effect-bend-kind-shell_lower = सीप, निचला किनारा
effect-bend-kind-shell_upper = सीप, ऊपरी किनारा
effect-bend-axis = किसके साथ-साथ
effect-bend-axis-across = चौड़ाई
effect-bend-axis-down = ऊँचाई
effect-bend-bend = मोड़ की ताकत
effect-bend-horizontal = बगल में झुकाव
effect-bend-vertical = पीछे की ओर झुकाव

effect-bulge = उभार
effect-bulge-center = केंद्र
effect-bulge-horizontal = क्षैतिज त्रिज्या
effect-bulge-vertical = लंबवत त्रिज्या
effect-bulge-amount = मात्रा

effect-corner_pin = कोने बाँधें
effect-corner_pin-upper_left = ऊपर बाएँ
effect-corner_pin-upper_right = ऊपर दाएँ
effect-corner_pin-lower_left = नीचे बाएँ
effect-corner_pin-lower_right = नीचे दाएँ

effect-displacement_map = विस्थापन मैप
effect-displacement_map-map = मैप लेयर
effect-displacement_map-place = मैप की जगह
effect-displacement_map-place-stretched = लेयर पर फैला हुआ
effect-displacement_map-place-in_place = अपनी जगह पर
effect-displacement_map-horizontal_by = क्षैतिज का आधार
effect-displacement_map-horizontal_by-red = लाल
effect-displacement_map-horizontal_by-green = हरा
effect-displacement_map-horizontal_by-blue = नीला
effect-displacement_map-horizontal_by-alpha = अल्फ़ा
effect-displacement_map-horizontal_by-luminance = दीप्ति
effect-displacement_map-horizontal_by-lightness = हल्कापन
effect-displacement_map-horizontal_by-saturation = संतृप्ति
effect-displacement_map-horizontal_by-hue = रंगत
effect-displacement_map-horizontal_by-off = बंद
effect-displacement_map-horizontal = क्षैतिज, अधिकतम
effect-displacement_map-vertical_by = लंबवत का आधार
effect-displacement_map-vertical_by-red = लाल
effect-displacement_map-vertical_by-green = हरा
effect-displacement_map-vertical_by-blue = नीला
effect-displacement_map-vertical_by-alpha = अल्फ़ा
effect-displacement_map-vertical_by-luminance = दीप्ति
effect-displacement_map-vertical_by-lightness = हल्कापन
effect-displacement_map-vertical_by-saturation = संतृप्ति
effect-displacement_map-vertical_by-hue = रंगत
effect-displacement_map-vertical_by-off = बंद
effect-displacement_map-vertical = लंबवत, अधिकतम
effect-displacement_map-wrap = किनारे से घुमाएँ

effect-lens_distortion = लेंस विकृति
effect-lens_distortion-field_of_view = दृश्य क्षेत्र
effect-lens_distortion-reverse = सीधा करें
effect-lens_distortion-along = किस दिशा में नापें
effect-lens_distortion-along-width = चौड़ाई
effect-lens_distortion-along-height = ऊँचाई
effect-lens_distortion-along-diagonal = विकर्ण
effect-lens_distortion-center = केंद्र

effect-enlarge = विवरण सहित बड़ा करें
effect-enlarge-center = केंद्र
effect-enlarge-scale = स्केल
effect-enlarge-detail = विवरण
effect-enlarge-noise = नॉइज़ हटाएँ

effect-reshape = रूपरेखा बदलें
effect-reshape-first = पहली रूपरेखा
effect-reshape-second = दूसरी रूपरेखा
effect-reshape-limit = सीमा
effect-reshape-amount = मात्रा
effect-reshape-shift = रूपरेखा के साथ खिसकाव

effect-smear = फैलाना
effect-smear-part = भाग
effect-smear-way = पथ
effect-smear-amount = मात्रा
effect-smear-reach = पहुँच
effect-smear-turn = घुमाव
effect-smear-size = अंत में आकार

effect-magnify = आवर्धक
effect-magnify-center = केंद्र
effect-magnify-magnification = आवर्धन
effect-magnify-size = आकार
effect-magnify-link = आवर्धन के साथ बढ़ता है
effect-magnify-link-none = कुछ नहीं
effect-magnify-link-size = आकार
effect-magnify-link-size_and_feather = आकार और फ़ेदर
effect-magnify-shape = आकृति
effect-magnify-shape-circle = वृत्त
effect-magnify-shape-square = वर्ग
effect-magnify-feather = फ़ेदर
effect-magnify-opacity = अपारदर्शिता
effect-magnify-blend = ब्लेंडिंग मोड
effect-magnify-blend-normal = सामान्य
effect-magnify-blend-darken = गहरा करें
effect-magnify-blend-multiply = गुणा
effect-magnify-blend-color_burn = कलर बर्न
effect-magnify-blend-linear_burn = लीनियर बर्न
effect-magnify-blend-darker_color = ज़्यादा गहरा रंग
effect-magnify-blend-add = जोड़ें
effect-magnify-blend-lighten = हल्का करें
effect-magnify-blend-screen = स्क्रीन
effect-magnify-blend-color_dodge = कलर डॉज
effect-magnify-blend-lighter_color = ज़्यादा हल्का रंग
effect-magnify-blend-overlay = ओवरले
effect-magnify-blend-soft_light = कोमल प्रकाश
effect-magnify-blend-hard_light = कड़ा प्रकाश
effect-magnify-blend-linear_light = रैखिक प्रकाश
effect-magnify-blend-vivid_light = चटख प्रकाश
effect-magnify-blend-pin_light = पिन प्रकाश
effect-magnify-blend-hard_mix = कड़ा मिश्रण
effect-magnify-blend-difference = अंतर
effect-magnify-blend-exclusion = अपवर्जन
effect-magnify-blend-subtract = घटाएँ
effect-magnify-blend-divide = भाग
effect-magnify-blend-hue = रंगत
effect-magnify-blend-saturation = संतृप्ति
effect-magnify-blend-color = रंग
effect-magnify-blend-luminosity = ज्योति

effect-polar = ध्रुवीय निर्देशांक
effect-polar-kind = रूपांतरण
effect-polar-kind-to_disc = लेयर से डिस्क
effect-polar-kind-to_flat = डिस्क से लेयर
effect-polar-amount = मात्रा

effect-ripple = लहरें
effect-ripple-center = केंद्र
effect-ripple-radius = त्रिज्या
effect-ripple-kind = प्रकार
effect-ripple-kind-straight = सीधी
effect-ripple-kind-round = भँवर के साथ
effect-ripple-width = लहर की चौड़ाई
effect-ripple-height = लहर की ऊँचाई
effect-ripple-phase = चरण

# For film from a camera that takes a picture row by row: what moves leans over.
effect-rolling_shutter = रोलिंग शटर सुधार
effect-rolling_shutter-rate = पहली से आख़िरी पंक्ति तक का समय
effect-rolling_shutter-scan = आख़िरी पंक्ति
effect-rolling_shutter-scan-down = नीचे
effect-rolling_shutter-scan-up = ऊपर
effect-rolling_shutter-scan-right = दाईं ओर
effect-rolling_shutter-scan-left = बाईं ओर
effect-rolling_shutter-method = किसके अनुसार सुधारें
effect-rolling_shutter-method-camera = कैमरे की गति
effect-rolling_shutter-method-pixels = हर पिक्सेल की गति
effect-rolling_shutter-fill = किनारे भरें

effect-spherize = गोला
effect-spherize-center = केंद्र
effect-spherize-radius = त्रिज्या
effect-spherize-amount = मात्रा

effect-turbulent_displace = अशांत विस्थापन
effect-turbulent_displace-kind = प्रकार
effect-turbulent_displace-kind-turbulent = अशांत
effect-turbulent_displace-kind-twist = ऐंठन
effect-turbulent_displace-kind-bulge = उभार
effect-turbulent_displace-kind-horizontal = क्षैतिज
effect-turbulent_displace-kind-vertical = लंबवत
effect-turbulent_displace-amount = मात्रा
effect-turbulent_displace-size = आकार
effect-turbulent_displace-offset = ऑफ़सेट
effect-turbulent_displace-complexity = जटिलता
effect-turbulent_displace-evolution = विकास
effect-turbulent_displace-seed = यादृच्छिक बीज
effect-turbulent_displace-pin = स्थिर किनारे
effect-turbulent_displace-pin-none = कोई नहीं
effect-turbulent_displace-pin-all = सभी
effect-turbulent_displace-pin-sides = बाएँ और दाएँ
effect-turbulent_displace-pin-top_bottom = ऊपर और नीचे
effect-turbulent_displace-pin-left = बाएँ
effect-turbulent_displace-pin-top = ऊपर
effect-turbulent_displace-pin-right = दाएँ
effect-turbulent_displace-pin-bottom = नीचे

effect-twirl = घुमाव
effect-twirl-center = केंद्र
effect-twirl-radius = त्रिज्या
effect-twirl-angle = कोण

effect-wave = लहर
effect-wave-kind = प्रकार
effect-wave-kind-sine = साइन
effect-wave-kind-triangle = त्रिभुज
effect-wave-kind-square = चौकोर
effect-wave-kind-sawtooth = आरी जैसी
effect-wave-kind-circles = अर्धवृत्त
effect-wave-kind-noise = यादृच्छिक
effect-wave-height = लहर की ऊँचाई
effect-wave-width = लहर की चौड़ाई
effect-wave-direction = दिशा
effect-wave-phase = चरण
effect-wave-pin = स्थिर किनारे
effect-wave-pin-none = कोई नहीं
effect-wave-pin-all = सभी
effect-wave-pin-sides = बाएँ और दाएँ
effect-wave-pin-top_bottom = ऊपर और नीचे
effect-wave-pin-left = बाएँ
effect-wave-pin-top = ऊपर
effect-wave-pin-right = दाएँ
effect-wave-pin-bottom = नीचे

effect-beam = किरण
effect-beam-start = शुरुआत
effect-beam-end = अंत
effect-beam-length = लंबाई
effect-beam-time = समय
effect-beam-start_width = शुरू में मोटाई
effect-beam-end_width = अंत में मोटाई
effect-beam-softness = कोमलता
effect-beam-inside = अंदर का रंग
effect-beam-outside = किनारे का रंग
effect-beam-blend = कहाँ बने
effect-beam-blend-over = लेयर के ऊपर
effect-beam-blend-inside = सिर्फ़ लेयर पर
effect-beam-blend-alone = लेयर के बिना
effect-beam-amount = मात्रा

effect-cells = कोशिकाएँ
effect-cells-kind = प्रकार
effect-cells-kind-bubbles = बुलबुले
effect-cells-kind-borders = सीमाएँ
effect-cells-kind-plates = पट्टियाँ
effect-cells-size = आकार
effect-cells-offset = ऑफ़सेट
effect-cells-disorder = अव्यवस्था
effect-cells-contrast = कंट्रास्ट
effect-cells-invert = उलटें
effect-cells-evolution = विकास
effect-cells-seed = यादृच्छिक बीज
effect-cells-dark = गहरा रंग
effect-cells-bright = हल्का रंग
effect-cells-blend = कहाँ बने
effect-cells-blend-over = लेयर के ऊपर
effect-cells-blend-inside = सिर्फ़ लेयर पर
effect-cells-blend-alone = लेयर के बिना
effect-cells-amount = मात्रा

effect-checkerboard = शतरंज की बिसात
effect-checkerboard-anchor = एंकर
effect-checkerboard-width = खाने की चौड़ाई
effect-checkerboard-height = खाने की ऊँचाई
effect-checkerboard-color = रंग
effect-checkerboard-blend = कहाँ बने
effect-checkerboard-blend-over = लेयर के ऊपर
effect-checkerboard-blend-inside = सिर्फ़ लेयर पर
effect-checkerboard-blend-alone = लेयर के बिना
effect-checkerboard-amount = मात्रा

effect-ellipse = दीर्घवृत्त
effect-ellipse-center = केंद्र
effect-ellipse-width = चौड़ाई
effect-ellipse-height = ऊँचाई
effect-ellipse-thickness = छल्ले की मोटाई
effect-ellipse-feather = फ़ेदर
effect-ellipse-invert = उलटें
effect-ellipse-color = रंग
effect-ellipse-blend = कहाँ बने
effect-ellipse-blend-over = लेयर के ऊपर
effect-ellipse-blend-inside = सिर्फ़ लेयर पर
effect-ellipse-blend-alone = लेयर के बिना
effect-ellipse-amount = मात्रा

effect-grid = ग्रिड
effect-grid-anchor = एंकर
effect-grid-width = खाने की चौड़ाई
effect-grid-height = खाने की ऊँचाई
effect-grid-border = रेखाओं की मोटाई
effect-grid-color = रंग
effect-grid-blend = कहाँ बने
effect-grid-blend-over = लेयर के ऊपर
effect-grid-blend-inside = सिर्फ़ लेयर पर
effect-grid-blend-alone = लेयर के बिना
effect-grid-amount = मात्रा

effect-lens_flare = लेंस फ़्लेयर
effect-lens_flare-light = प्रकाश स्रोत
effect-lens_flare-size = आकार
effect-lens_flare-brightness = चमक
effect-lens_flare-color = रंग
effect-lens_flare-rays = किरणें
effect-lens_flare-turn = किरणों का घुमाव
effect-lens_flare-ghosts = प्रतिबिंब
effect-lens_flare-blend = मोड
effect-lens_flare-blend-add = जोड़ें
effect-lens_flare-blend-screen = स्क्रीन
effect-lens_flare-blend-alone = लेयर के बिना

effect-lightning = बिजली
effect-lightning-start = शुरुआत
effect-lightning-end = अंत
effect-lightning-amplitude = आयाम
effect-lightning-detail = विवरण
effect-lightning-branches = शाखाएँ
effect-lightning-width = रेखाओं की मोटाई
effect-lightning-glow = चमक की त्रिज्या
effect-lightning-core = केंद्र का रंग
effect-lightning-color = चमक का रंग
effect-lightning-evolution = विकास
effect-lightning-seed = यादृच्छिक बीज
effect-lightning-blend = कहाँ बने
effect-lightning-blend-over = लेयर के ऊपर
effect-lightning-blend-inside = सिर्फ़ लेयर पर
effect-lightning-blend-alone = लेयर के बिना
effect-lightning-amount = मात्रा

effect-mask_stroke = मास्क की रेखा
effect-mask_stroke-mask = मास्क
effect-mask_stroke-in_turn = मास्क बारी-बारी से
effect-mask_stroke-color = रंग
effect-mask_stroke-width = मोटाई
effect-mask_stroke-softness = कोमलता
effect-mask_stroke-spacing = छापों की दूरी
effect-mask_stroke-start = शुरुआत
effect-mask_stroke-end = अंत
effect-mask_stroke-blend = कहाँ बने
effect-mask_stroke-blend-over = लेयर के ऊपर
effect-mask_stroke-blend-inside = सिर्फ़ लेयर पर
effect-mask_stroke-blend-alone = लेयर के बिना
effect-mask_stroke-blend-reveal = लेयर को उजागर करे
effect-mask_stroke-amount = मात्रा

# Sound as a picture: how strong each pitch is, and the wave.
effect-sound_spectrum = ध्वनि स्पेक्ट्रम
effect-sound_spectrum-sound = ध्वनि स्रोत
effect-sound_spectrum-channel = चैनल
effect-sound_spectrum-channel-both = दोनों
effect-sound_spectrum-channel-left = बायाँ
effect-sound_spectrum-channel-right = दायाँ
effect-sound_spectrum-start = शुरुआत
effect-sound_spectrum-end = अंत
effect-sound_spectrum-form = आकृति
effect-sound_spectrum-form-line = रेखा
effect-sound_spectrum-form-circle = शुरुआत के चारों ओर वृत्त
effect-sound_spectrum-form-mask = मास्क के साथ-साथ
effect-sound_spectrum-mask = मास्क
effect-sound_spectrum-style = शैली
effect-sound_spectrum-style-bars = पट्टियाँ
effect-sound_spectrum-style-line = रेखा
effect-sound_spectrum-style-dots = बिंदु
effect-sound_spectrum-side = किस ओर
effect-sound_spectrum-side-both = दोनों ओर
effect-sound_spectrum-side-above = ऊपर
effect-sound_spectrum-side-below = नीचे
effect-sound_spectrum-bars = पट्टियों की संख्या
effect-sound_spectrum-low = न्यूनतम आवृत्ति, Hz
effect-sound_spectrum-high = अधिकतम आवृत्ति, Hz
effect-sound_spectrum-scale = आवृत्तियों का फैलाव
effect-sound_spectrum-scale-octaves = ऑक्टेव के अनुसार
effect-sound_spectrum-scale-hertz = हर्ट्ज़ में बराबर
effect-sound_spectrum-range = सबसे धीमा स्तर, पूरे स्तर से dB नीचे
effect-sound_spectrum-window = औसत की अवधि, मि.से.
effect-sound_spectrum-height = ऊँचाई
effect-sound_spectrum-thickness = मोटाई
effect-sound_spectrum-softness = कोमलता
effect-sound_spectrum-color = रंग
effect-sound_spectrum-blend = कहाँ बने
effect-sound_spectrum-blend-over = लेयर के ऊपर
effect-sound_spectrum-blend-inside = सिर्फ़ लेयर पर
effect-sound_spectrum-blend-alone = लेयर के बिना
effect-sound_spectrum-amount = मात्रा
effect-sound_spectrum-color_end = पूरी ऊँचाई पर रंग

effect-sound_wave = ध्वनि तरंग
effect-sound_wave-sound = ध्वनि स्रोत
effect-sound_wave-channel = चैनल
effect-sound_wave-channel-both = दोनों
effect-sound_wave-channel-left = बायाँ
effect-sound_wave-channel-right = दायाँ
effect-sound_wave-start = शुरुआत
effect-sound_wave-end = अंत
effect-sound_wave-form = आकृति
effect-sound_wave-form-line = रेखा
effect-sound_wave-form-circle = शुरुआत के चारों ओर वृत्त
effect-sound_wave-form-mask = मास्क के साथ-साथ
effect-sound_wave-mask = मास्क
effect-sound_wave-style = शैली
effect-sound_wave-style-bars = पट्टियाँ
effect-sound_wave-style-line = रेखा
effect-sound_wave-style-dots = बिंदु
effect-sound_wave-points = बिंदुओं की संख्या
effect-sound_wave-window = दिखाई गई अवधि, मि.से.
effect-sound_wave-height = ऊँचाई
effect-sound_wave-thickness = मोटाई
effect-sound_wave-softness = कोमलता
effect-sound_wave-color = रंग
effect-sound_wave-blend = कहाँ बने
effect-sound_wave-blend-over = लेयर के ऊपर
effect-sound_wave-blend-inside = सिर्फ़ लेयर पर
effect-sound_wave-blend-alone = लेयर के बिना
effect-sound_wave-amount = मात्रा

effect-color_key = रंग हटाएँ
effect-color_key-color = रंग
effect-color_key-tolerance = छूट
effect-color_key-softness = कोमलता
effect-color_key-invert = सिर्फ़ यही रंग
effect-color_key-shift = किनारा खिसकाएँ
effect-color_key-edge_softness = किनारे की कोमलता
effect-color_key-sides = सिरे न छुएँ
effect-color_key-view = दिखाएँ
effect-color_key-view-result = नतीजा
effect-color_key-view-matte = जो बचता है

effect-cryptomatte = वस्तुओं से मैट
effect-cryptomatte-layer = वस्तुओं वाली लेयर (कोई नहीं: यही)
effect-cryptomatte-group = समूह
effect-cryptomatte-objects = वस्तुएँ
effect-cryptomatte-invert = उलटें
effect-cryptomatte-view = दिखाएँ
effect-cryptomatte-view-result = नतीजा
effect-cryptomatte-view-matte = जो बचता है
effect-cryptomatte-view-colours = सभी वस्तुएँ रंगों में

effect-difference_key = अंतर से हटाएँ
effect-difference_key-map = किससे तुलना
effect-difference_key-place = लेयर की जगह
effect-difference_key-place-stretched = लेयर पर फैली हुई
effect-difference_key-place-in_place = अपनी जगह पर
effect-difference_key-tolerance = छूट
effect-difference_key-softness = कोमलता
effect-difference_key-invert = समान हिस्सा रखें
effect-difference_key-shift = किनारा खिसकाएँ
effect-difference_key-edge_softness = किनारे की कोमलता
effect-difference_key-sides = सिरे न छुएँ
effect-difference_key-view = दिखाएँ
effect-difference_key-view-result = नतीजा
effect-difference_key-view-matte = जो बचता है

effect-luma_key = चमक से हटाएँ
effect-luma_key-channel = आधार
effect-luma_key-channel-lightness = चमक
effect-luma_key-channel-red = लाल
effect-luma_key-channel-green = हरा
effect-luma_key-channel-blue = नीला
effect-luma_key-low = यहाँ से रखें
effect-luma_key-low_softness = नीचे की कोमलता
effect-luma_key-high = यहाँ तक रखें
effect-luma_key-high_softness = ऊपर की कोमलता
effect-luma_key-invert = उलटें
effect-luma_key-shift = किनारा खिसकाएँ
effect-luma_key-edge_softness = किनारे की कोमलता
effect-luma_key-sides = सिरे न छुएँ
effect-luma_key-view = दिखाएँ
effect-luma_key-view-result = नतीजा
effect-luma_key-view-matte = जो बचता है

effect-range_key = रंगों का दायरा हटाएँ
effect-range_key-hue = रंगत
effect-range_key-hue_width = रंगत का दायरा
effect-range_key-saturation_low = संतृप्ति, से
effect-range_key-saturation_high = संतृप्ति, तक
effect-range_key-brightness_low = चमक, से
effect-range_key-brightness_high = चमक, तक
effect-range_key-softness = कोमलता
effect-range_key-invert = सिर्फ़ यही दायरा
effect-range_key-shift = किनारा खिसकाएँ
effect-range_key-edge_softness = किनारे की कोमलता
effect-range_key-sides = सिरे न छुएँ
effect-range_key-view = दिखाएँ
effect-range_key-view-result = नतीजा
effect-range_key-view-matte = जो बचता है

effect-screen_key = हरी स्क्रीन हटाएँ
effect-screen_key-color = स्क्रीन का रंग
effect-screen_key-protect = बाकी रंग बचाएँ
effect-screen_key-gain = ताकत
effect-screen_key-edge = किनारे की चौड़ाई
effect-screen_key-clip_black = यहाँ तक पारदर्शी
effect-screen_key-clip_white = यहाँ से अपारदर्शी
effect-screen_key-shift = किनारा खिसकाएँ
effect-screen_key-edge_softness = किनारे की कोमलता
effect-screen_key-sides = सिरे न छुएँ
effect-screen_key-view = दिखाएँ
effect-screen_key-view-result = नतीजा
effect-screen_key-view-matte = जो बचता है

effect-spill = स्क्रीन की झलक हटाएँ
effect-spill-color = स्क्रीन का रंग
effect-spill-amount = मात्रा
effect-spill-protect = बाकी रंग बचाएँ
effect-spill-keep_light = ज्योति बनाए रखें
effect-spill-tint = रोशनी का रंग

effect-fractal_noise = फ़्रैक्टल नॉइज़
effect-fractal_noise-kind = प्रकार
effect-fractal_noise-kind-basic = सामान्य
effect-fractal_noise-kind-turbulent = अशांत
effect-fractal_noise-kind-ridged = कटक
effect-fractal_noise-invert = उलटें
effect-fractal_noise-contrast = कंट्रास्ट
effect-fractal_noise-brightness = चमक
effect-fractal_noise-size = आकार
effect-fractal_noise-stretch = खिंचाव
effect-fractal_noise-rotation = घुमाव
effect-fractal_noise-offset = ऑफ़सेट
effect-fractal_noise-complexity = जटिलता
effect-fractal_noise-influence = विवरण की ताकत
effect-fractal_noise-detail = विवरण का आकार
effect-fractal_noise-evolution = विकास
effect-fractal_noise-cycle = लूप, चक्कर
effect-fractal_noise-seed = यादृच्छिक बीज
effect-fractal_noise-amount = मात्रा

effect-dust_and_scratches = धूल और खरोंचें
effect-dust_and_scratches-radius = त्रिज्या
effect-dust_and_scratches-threshold = सीमा

effect-grain = ग्रेन जोड़ें
effect-grain-amount = मात्रा
effect-grain-size = आकार
effect-grain-color = रंग
effect-grain-shadows = छाया
effect-grain-midtones = मध्यम टोन
effect-grain-highlights = हाइलाइट
effect-grain-moves = हर फ़्रेम में नया
effect-grain-seed = यादृच्छिक बीज

effect-match_grain = ग्रेन का मिलान
effect-match_grain-like = नमूना लेयर
effect-match_grain-place = स्थिति
effect-match_grain-place-stretched = लेयर पर फैली हुई
effect-match_grain-place-in_place = कंपोज़िशन के अनुसार
effect-match_grain-amount = मात्रा
effect-match_grain-color = रंग
effect-match_grain-moves = हर फ़्रेम में नया
effect-match_grain-seed = यादृच्छिक बीज

effect-median = मीडियन
effect-median-radius = त्रिज्या
effect-median-alpha = अल्फ़ा भी

effect-noise = नॉइज़
effect-noise-amount = मात्रा
effect-noise-kind = प्रकार
effect-noise-kind-even = एकसमान
effect-noise-kind-bell = गॉसियन
effect-noise-color = रंगीन
effect-noise-moves = हर फ़्रेम में नया
effect-noise-seed = यादृच्छिक बीज

effect-remove_grain = ग्रेन हटाएँ
effect-remove_grain-amount = चमक का ग्रेन
effect-remove_grain-color = रंग का ग्रेन
effect-remove_grain-frames = पास के फ़्रेम इस्तेमाल करें
effect-remove_grain-view = दिखाएँ
effect-remove_grain-view-result = नतीजा
effect-remove_grain-view-grain = जो हटता है

effects-no-layer = कोई नहीं
effects-no-objects = फ़ाइल में कोई वस्तु नहीं
effects-this-layer = यही लेयर
effects-all-masks = सभी मास्क
effects-no-mask = कोई मास्क नहीं
effects-no-masks = अभी कोई मास्क नहीं
effects-mask-gone = हटाया गया मास्क
effects-is-on = चालू
effects-off = बंद
effects-names-hint = हर पंक्ति में एक

effect-angle_control = कोण कंट्रोल
effect-angle_control-angle = कोण

effect-checkbox_control = चेकबॉक्स कंट्रोल
effect-checkbox_control-checkbox = चेकबॉक्स

effect-color_control = रंग कंट्रोल
effect-color_control-color = रंग

effect-dropdown_menu_control = मेनू कंट्रोल
effect-dropdown_menu_control-menu = मेनू
effect-dropdown_menu_control-items = आइटम

effect-layer_control = लेयर कंट्रोल
effect-layer_control-layer = लेयर

effect-point_control = बिंदु कंट्रोल
effect-point_control-point = बिंदु

effect-slider_control = स्लाइडर कंट्रोल
effect-slider_control-slider = स्लाइडर

effect-channels = चैनल बदलें
effect-channels-red = लाल का स्रोत
effect-channels-red-red = लाल
effect-channels-red-green = हरा
effect-channels-red-blue = नीला
effect-channels-red-alpha = अपारदर्शिता
effect-channels-red-lightness = चमक
effect-channels-red-other_red = दूसरी का लाल
effect-channels-red-other_green = दूसरी का हरा
effect-channels-red-other_blue = दूसरी का नीला
effect-channels-red-other_alpha = दूसरी की अपारदर्शिता
effect-channels-red-other_lightness = दूसरी की चमक
effect-channels-red-full = पूरा
effect-channels-red-none = खाली
effect-channels-green = हरे का स्रोत
effect-channels-green-red = लाल
effect-channels-green-green = हरा
effect-channels-green-blue = नीला
effect-channels-green-alpha = अपारदर्शिता
effect-channels-green-lightness = चमक
effect-channels-green-other_red = दूसरी का लाल
effect-channels-green-other_green = दूसरी का हरा
effect-channels-green-other_blue = दूसरी का नीला
effect-channels-green-other_alpha = दूसरी की अपारदर्शिता
effect-channels-green-other_lightness = दूसरी की चमक
effect-channels-green-full = पूरा
effect-channels-green-none = खाली
effect-channels-blue = नीले का स्रोत
effect-channels-blue-red = लाल
effect-channels-blue-green = हरा
effect-channels-blue-blue = नीला
effect-channels-blue-alpha = अपारदर्शिता
effect-channels-blue-lightness = चमक
effect-channels-blue-other_red = दूसरी का लाल
effect-channels-blue-other_green = दूसरी का हरा
effect-channels-blue-other_blue = दूसरी का नीला
effect-channels-blue-other_alpha = दूसरी की अपारदर्शिता
effect-channels-blue-other_lightness = दूसरी की चमक
effect-channels-blue-full = पूरा
effect-channels-blue-none = खाली
effect-channels-alpha = अपारदर्शिता का स्रोत
effect-channels-alpha-red = लाल
effect-channels-alpha-green = हरा
effect-channels-alpha-blue = नीला
effect-channels-alpha-alpha = अपारदर्शिता
effect-channels-alpha-lightness = चमक
effect-channels-alpha-other_red = दूसरी का लाल
effect-channels-alpha-other_green = दूसरी का हरा
effect-channels-alpha-other_blue = दूसरी का नीला
effect-channels-alpha-other_alpha = दूसरी की अपारदर्शिता
effect-channels-alpha-other_lightness = दूसरी की चमक
effect-channels-alpha-full = पूरा
effect-channels-alpha-none = खाली
effect-channels-map = दूसरी लेयर
effect-channels-place = लेयर की जगह
effect-channels-place-stretched = लेयर पर फैली हुई
effect-channels-place-in_place = अपनी जगह पर

effect-channel_space = चैनल रंगत या चमक में
effect-channel_space-space = चैनल बनते हैं
effect-channel_space-space-hsl = रंगत, संतृप्ति, ज्योति
effect-channel_space-space-hsv = रंगत, संतृप्ति, मान
effect-channel_space-space-yuv = YUV
effect-channel_space-back = वापस लाल, हरे, नीले में

effect-invert = रंग उलटें
effect-invert-channel = चैनल
effect-invert-channel-rgb = सभी रंग
effect-invert-channel-red = लाल
effect-invert-channel-green = हरा
effect-invert-channel-blue = नीला
effect-invert-channel-alpha = अपारदर्शिता
effect-invert-channel-lightness = हल्कापन
effect-invert-amount = मात्रा

effect-layer_matte = लेयर से मैट
effect-layer_matte-map = लेयर (कोई नहीं: यही)
effect-layer_matte-place = लेयर की जगह
effect-layer_matte-place-stretched = लेयर पर फैली हुई
effect-layer_matte-place-in_place = अपनी जगह पर
effect-layer_matte-channel = मैट का आधार
effect-layer_matte-channel-alpha = अपारदर्शिता
effect-layer_matte-channel-lightness = चमक
effect-layer_matte-channel-red = लाल
effect-layer_matte-channel-green = हरा
effect-layer_matte-channel-blue = नीला
effect-layer_matte-invert = उलटा
effect-layer_matte-keep_own = अल्फ़ा बचाएँ

effect-unmult = काला हटाएँ
effect-unmult-black = यहाँ तक काला

effect-matte_clean = मैट साफ़ करें
effect-matte_clean-clip_black = यहाँ तक पारदर्शी
effect-matte_clean-clip_white = यहाँ से अपारदर्शी
effect-matte_clean-specks = धब्बे हटाएँ, इतने तक
effect-matte_clean-holes = छेद भरें, इतने तक
effect-matte_clean-view = दिखाएँ
effect-matte_clean-view-result = नतीजा
effect-matte_clean-view-matte = मैट

effect-matte_edge = मैट का किनारा
effect-matte_edge-shift = किनारा खिसकाएँ
effect-matte_edge-softness = कोमलता
effect-matte_edge-second_shift = फिर दोबारा खिसकाएँ
effect-matte_edge-sides = सिरे न छुएँ
effect-matte_edge-view = दिखाएँ
effect-matte_edge-view-result = नतीजा
effect-matte_edge-view-matte = मैट

effect-matte_steady = मैट स्थिर करें
effect-matte_steady-frames = हर ओर फ़्रेम
effect-matte_steady-amount = मात्रा
effect-matte_steady-limit = सबसे बड़ा कंपन
effect-matte_steady-view = दिखाएँ
effect-matte_steady-view-result = नतीजा
effect-matte_steady-view-matte = मैट

# Echoes come after the layer, or before it if the seconds are negative.
effect-echo = गूँज
effect-echo-delay = गूँजों के बीच सेकंड
effect-echo-count = गूँजों की संख्या
effect-echo-strength = पहली की ताकत
effect-echo-fade = हर बार कमी
effect-echo-mode = कैसे मिलें
effect-echo-mode-behind = लेयर के पीछे
effect-echo-mode-in_front = लेयर के आगे
effect-echo-mode-add = जोड़ें
effect-echo-mode-screen = स्क्रीन
effect-echo-mode-lighter = जो ज़्यादा उजला हो
effect-echo-mode-darker = जो ज़्यादा गहरा हो
effect-echo-mode-average = औसत

# Choppy movement: fewer pictures a second than the composition has.
# For film that was shot with a short exposure, or drawn.
effect-motion_trail = तस्वीर से गति धुंधलापन
effect-motion_trail-shutter = शटर कोण

effect-posterize_time = झटकेदार गति
effect-posterize_time-rate = तस्वीरें/सेकंड

effect-time_displacement = समय में विस्थापन
effect-time_displacement-map = मैप लेयर (कोई नहीं: यही)
effect-time_displacement-place = मैप की जगह
effect-time_displacement-place-stretched = लेयर पर फैला हुआ
effect-time_displacement-place-in_place = अपनी जगह पर
effect-time_displacement-time = काला/सफ़ेद, सेकंड
effect-time_displacement-steps = पल/सेकंड
effect-time_displacement-mix = पास के पल मिलाएँ
