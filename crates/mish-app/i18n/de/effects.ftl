# SPDX-License-Identifier: GPL-3.0-only
# Effects: effect-<effect> is its name, effect-<effect>-<parameter> that of a parameter, and
# with -<item> after it that of a choice in a menu.

effects-category-blur = Weich- und Scharfzeichnen
effects-category-channel = Kanäle
effects-category-color = Farbe
effects-category-control = Ausdruckssteuerung
effects-category-distort = Verzerren
effects-category-generate = Generieren
effects-category-key = Keying
effects-category-noise = Rauschen und Korn
effects-category-stylize = Stilisieren
effects-category-time = Zeit
effects-category-transition = Übergänge

effects-search = Effekte und Vorlagen suchen
effects-presets = Meine Vorlagen
effects-apply = Auf ausgewählte Ebenen anwenden
effects-add = Effekt hinzufügen
effects-on = Effekt ist an
pick-color = Farbe aus dem Bild aufnehmen
pick-objects = Objekte im Bild auswählen
effects-reset = Zurücksetzen
effects-pick-layer = Wählen Sie eine Ebene mit Bild
effects-none = Keine Effekte
effects-none-hint = Ziehen Sie einen hierher oder fügen Sie ihn mit dem Plus hinzu
effects-no-picture = Diese Ebene hat kein Bild, das sich ändern ließe, aber sie kann Steuerungen für Ausdrücke haben
effects-only-sound = Diese Ebene ist nur zu hören. Fügen Sie „Tonspektrum“ oder „Tonwellenform“ aus „Generieren“ hinzu, um sie zu sehen, oder Steuerungen für Ausdrücke
effects-locked = Die Ebene ist gesperrt
effects-unknown = Diese Version des Programms kennt diesen Effekt nicht. Im Projekt bleibt er unverändert
effects-preset-title = Vorlage speichern
effects-preset-replaces = Ersetzt die Vorlage mit diesem Namen
effects-preset-saved = Vorlage gespeichert: { $name }
effects-preset-failed = Die Vorlage konnte nicht geändert werden: { $why }
effects-delete-preset = Vorlage löschen
effects-delete-for-good = Endgültig löschen
effects-broken-presets = { $n ->
    [one] { $n } Vorlagendatei ist nicht lesbar
   *[other] { $n } Vorlagendateien sind nicht lesbar
}

curve-add = Punkt hinzufügen
curve-point = Punkt { $n }
curve-input = Eingabe
curve-output = Ausgabe
curve-delete = Punkt löschen
curve-straight = Begradigen

table-choose = Datei wählen…
table-missing = { $file } wurde nicht gefunden, der Effekt ändert nichts
table-unreadable = { $file } ist nicht als LUT lesbar, der Effekt ändert nichts

effect-box_blur = Kastenweichzeichner
effect-box_blur-radius = Radius
effect-box_blur-iterations = Durchgänge
effect-box_blur-directions = Richtungen
effect-box_blur-directions-both = Beide
effect-box_blur-directions-across = Horizontal
effect-box_blur-directions-down = Vertikal
effect-box_blur-keep_shape = Umriss halten

effect-channel_blur = Kanäle weichzeichnen
effect-channel_blur-red = Radius Rot
effect-channel_blur-green = Radius Grün
effect-channel_blur-blue = Radius Blau
effect-channel_blur-alpha = Radius Deckkraft
effect-channel_blur-directions = Richtungen
effect-channel_blur-directions-both = Beide
effect-channel_blur-directions-across = Horizontal
effect-channel_blur-directions-down = Vertikal

effect-directional_blur = Richtungsunschärfe
effect-directional_blur-direction = Richtung
effect-directional_blur-length = Länge

effect-gaussian_blur = Gaußsche Unschärfe
effect-gaussian_blur-radius = Radius
effect-gaussian_blur-directions = Richtungen
effect-gaussian_blur-directions-both = Beide
effect-gaussian_blur-directions-across = Horizontal
effect-gaussian_blur-directions-down = Vertikal
effect-gaussian_blur-keep_shape = Umriss halten

effect-lens_blur = Objektivunschärfe
effect-lens_blur-radius = Radius
effect-lens_blur-shape = Blendenform
effect-lens_blur-shape-circle = Kreis
effect-lens_blur-shape-three = 3 Lamellen
effect-lens_blur-shape-four = 4 Lamellen
effect-lens_blur-shape-five = 5 Lamellen
effect-lens_blur-shape-six = 6 Lamellen
effect-lens_blur-shape-seven = 7 Lamellen
effect-lens_blur-shape-eight = 8 Lamellen
effect-lens_blur-rotation = Drehung
effect-lens_blur-roundness = Rundheit
effect-lens_blur-highlights = Lichtverstärkung
effect-lens_blur-threshold = Lichtschwelle
effect-lens_blur-map = Tiefenkarte
effect-lens_blur-place = Lage der Karte
effect-lens_blur-place-stretched = Auf die Ebene gestreckt
effect-lens_blur-place-in_place = An ihrem Platz
effect-lens_blur-focus = Tiefe im Fokus

effect-map_blur = Unschärfe nach Karte
effect-map_blur-radius = Radius
effect-map_blur-map = Kartenebene
effect-map_blur-place = Lage der Karte
effect-map_blur-place-stretched = Auf die Ebene gestreckt
effect-map_blur-place-in_place = An ihrem Platz
effect-map_blur-invert = Dunkles unscharf

effect-sharpen = Scharfzeichnen
effect-sharpen-amount = Stärke
effect-sharpen-radius = Radius
effect-sharpen-threshold = Schwellenwert

effect-spin_blur = Drehunschärfe
effect-spin_blur-center = Mitte
effect-spin_blur-angle = Winkel

effect-surface_blur = Weichzeichnen mit scharfen Kanten
effect-surface_blur-radius = Radius
effect-surface_blur-threshold = Schwellenwert
effect-surface_blur-view = Ansicht
effect-surface_blur-view-picture = Bild
effect-surface_blur-view-edges = Kanten
effect-surface_blur-view-both = Kanten über dem Bild

effect-zoom_blur = Zoom-Unschärfe
effect-zoom_blur-center = Mitte
effect-zoom_blur-amount = Stärke

effect-color_balance = Farbbalance
effect-color_balance-shadow_red = Tiefen: Rot
effect-color_balance-shadow_green = Tiefen: Grün
effect-color_balance-shadow_blue = Tiefen: Blau
effect-color_balance-middle_red = Mitteltöne: Rot
effect-color_balance-middle_green = Mitteltöne: Grün
effect-color_balance-middle_blue = Mitteltöne: Blau
effect-color_balance-light_red = Lichter: Rot
effect-color_balance-light_green = Lichter: Grün
effect-color_balance-light_blue = Lichter: Blau
effect-color_balance-keep_light = Luminanz erhalten

effect-curves = Kurven
effect-curves-all = Alle Farben
effect-curves-red = Rot
effect-curves-green = Grün
effect-curves-blue = Blau
effect-curves-alpha = Alpha

effect-exposure = Belichtung
effect-exposure-stops = Blendenstufen
effect-exposure-offset = Versatz
effect-exposure-gamma = Gamma

effect-hue_saturation = Farbton/Sättigung
effect-hue_saturation-range = Farben
effect-hue_saturation-range-all = Alle
effect-hue_saturation-range-reds = Rottöne
effect-hue_saturation-range-yellows = Gelbtöne
effect-hue_saturation-range-greens = Grüntöne
effect-hue_saturation-range-cyans = Cyantöne
effect-hue_saturation-range-blues = Blautöne
effect-hue_saturation-range-magentas = Magentatöne
effect-hue_saturation-hue = Farbton
effect-hue_saturation-saturation = Sättigung
effect-hue_saturation-lightness = Helligkeit
effect-hue_saturation-colorize = Einfärben

effect-levels = Tonwertkorrektur
effect-levels-channel = Kanal
effect-levels-channel-all = Alle Farben
effect-levels-channel-red = Rot
effect-levels-channel-green = Grün
effect-levels-channel-blue = Blau
effect-levels-channel-alpha = Alpha
effect-levels-black = Schwarz, Eingabe
effect-levels-white = Weiß, Eingabe
effect-levels-gamma = Gamma
effect-levels-out_black = Schwarz, Ausgabe
effect-levels-out_white = Weiß, Ausgabe
effect-levels-clip_black = Schwarz kappen
effect-levels-clip_white = Weiß kappen

effect-lut = LUT anwenden
effect-lut-file = Datei
effect-lut-amount = Stärke

effect-photo_filter = Fotofilter
effect-photo_filter-color = Farbe
effect-photo_filter-density = Dichte
effect-photo_filter-keep_light = Luminanz erhalten

effect-tint = Färbung
effect-tint-black = Schwarz wird zu
effect-tint-white = Weiß wird zu
effect-tint-amount = Stärke

effect-tritone = Dreifarbig
effect-tritone-shadows = Tiefen
effect-tritone-middle = Mitteltöne
effect-tritone-highlights = Lichter
effect-tritone-amount = Stärke

effect-fill = Füllung
effect-fill-color = Farbe
effect-fill-amount = Stärke

effect-four_colors = 4-Farben-Verlauf
effect-four_colors-point_1 = Punkt 1
effect-four_colors-color_1 = Farbe 1
effect-four_colors-point_2 = Punkt 2
effect-four_colors-color_2 = Farbe 2
effect-four_colors-point_3 = Punkt 3
effect-four_colors-color_3 = Farbe 3
effect-four_colors-point_4 = Punkt 4
effect-four_colors-color_4 = Farbe 4
effect-four_colors-softness = Weichheit
effect-four_colors-scatter = Streuung
effect-four_colors-amount = Stärke

effect-gradient = Verlauf
effect-gradient-start = Anfang
effect-gradient-start_color = Anfangsfarbe
effect-gradient-end = Ende
effect-gradient-end_color = Endfarbe
effect-gradient-shape = Form
effect-gradient-shape-linear = Linearer Verlauf
effect-gradient-shape-radial = Radialer Verlauf
effect-gradient-scatter = Streuung
effect-gradient-amount = Stärke

effect-drop_shadow = Schlagschatten
effect-drop_shadow-color = Farbe
effect-drop_shadow-opacity = Deckkraft
effect-drop_shadow-direction = Richtung
effect-drop_shadow-distance = Abstand
effect-drop_shadow-softness = Weichheit
effect-drop_shadow-only = Nur Schatten

effect-glow = Leuchten
effect-glow-threshold = Schwellenwert
effect-glow-radius = Radius
effect-glow-intensity = Intensität
effect-glow-colors = Farben
effect-glow-colors-own = Der Ebene
effect-glow-colors-chosen = Gewählte
effect-glow-color = Farbe
effect-glow-mode = Modus
effect-glow-mode-add = Addieren
effect-glow-mode-screen = Negativ multiplizieren
effect-glow-only = Nur Leuchten

effect-mirror = Spiegel
effect-mirror-center = Mitte
effect-mirror-angle = Winkel

effect-offset = Versatz
effect-offset-center = Neue Mitte
effect-offset-original = Originalanteil

effect-gradient_wipe = Verlaufsblende
effect-gradient_wipe-completion = Fortschritt
effect-gradient_wipe-softness = Weichheit
effect-gradient_wipe-invert = Helles zuerst
effect-gradient_wipe-map = Kartenebene
effect-gradient_wipe-place = Lage der Karte
effect-gradient_wipe-place-stretched = Auf die Ebene gestreckt
effect-gradient_wipe-place-in_place = An ihrem Platz

effect-linear_wipe = Lineare Blende
effect-linear_wipe-completion = Fortschritt
effect-linear_wipe-angle = Richtung
effect-linear_wipe-feather = Weiche Kante

effect-radial_wipe = Radiale Blende
effect-radial_wipe-completion = Fortschritt
effect-radial_wipe-start = Startwinkel
effect-radial_wipe-center = Mitte
effect-radial_wipe-way = Drehsinn
effect-radial_wipe-way-clockwise = Im Uhrzeigersinn
effect-radial_wipe-way-counterclockwise = Gegen den Uhrzeigersinn
effect-radial_wipe-way-both = Beide Richtungen
effect-radial_wipe-feather = Weiche Kante

effect-motion_tile = Kacheln
effect-motion_tile-center = Kachelmitte
effect-motion_tile-tile_width = Kachelbreite
effect-motion_tile-tile_height = Kachelhöhe
effect-motion_tile-output_width = Ausgabebreite
effect-motion_tile-output_height = Ausgabehöhe
effect-motion_tile-mirror = Kanten spiegeln
effect-motion_tile-phase = Phase
effect-motion_tile-rows = Zeilen versetzen

effect-transform = Transformieren
effect-transform-anchor = Ankerpunkt
effect-transform-position = Position
effect-transform-uniform = Proportional
effect-transform-scale = Skalierung
effect-transform-scale_width = Breite skalieren
effect-transform-skew = Neigung
effect-transform-skew_axis = Neigungsachse
effect-transform-rotation = Drehung
effect-transform-opacity = Deckkraft

effect-bend = Biegung
effect-bend-kind = Form
effect-bend-kind-arc = Bogen
effect-bend-kind-arc_lower = Untere Kante
effect-bend-kind-arc_upper = Obere Kante
effect-bend-kind-arch = Torbogen
effect-bend-kind-bulge = Tonne
effect-bend-kind-flag = Flagge
effect-bend-kind-wave = Welle innen
effect-bend-kind-fish = Fisch
effect-bend-kind-rise = Anstieg
effect-bend-kind-inflate = Aufblasen
effect-bend-kind-squeeze = Quetschen
effect-bend-kind-shell_lower = Muschel, Unterkante
effect-bend-kind-shell_upper = Muschel, Oberkante
effect-bend-axis = Entlang
effect-bend-axis-across = Der Breite
effect-bend-axis-down = Der Höhe
effect-bend-bend = Stärke
effect-bend-horizontal = Seitlich neigen
effect-bend-vertical = Zurückneigen

effect-bulge = Wölbung
effect-bulge-center = Mitte
effect-bulge-horizontal = Horizontaler Radius
effect-bulge-vertical = Vertikaler Radius
effect-bulge-amount = Stärke

effect-corner_pin = Ecken verankern
effect-corner_pin-upper_left = Oben links
effect-corner_pin-upper_right = Oben rechts
effect-corner_pin-lower_left = Unten links
effect-corner_pin-lower_right = Unten rechts

effect-displacement_map = Verschiebungskarte
effect-displacement_map-map = Kartenebene
effect-displacement_map-place = Lage der Karte
effect-displacement_map-place-stretched = Auf die Ebene gestreckt
effect-displacement_map-place-in_place = An ihrem Platz
effect-displacement_map-horizontal_by = Horizontal nach
effect-displacement_map-horizontal_by-red = Rot
effect-displacement_map-horizontal_by-green = Grün
effect-displacement_map-horizontal_by-blue = Blau
effect-displacement_map-horizontal_by-alpha = Alpha
effect-displacement_map-horizontal_by-luminance = Luminanz
effect-displacement_map-horizontal_by-lightness = Helligkeit
effect-displacement_map-horizontal_by-saturation = Sättigung
effect-displacement_map-horizontal_by-hue = Farbton
effect-displacement_map-horizontal_by-off = Aus
effect-displacement_map-horizontal = Horizontal, höchstens
effect-displacement_map-vertical_by = Vertikal nach
effect-displacement_map-vertical_by-red = Rot
effect-displacement_map-vertical_by-green = Grün
effect-displacement_map-vertical_by-blue = Blau
effect-displacement_map-vertical_by-alpha = Alpha
effect-displacement_map-vertical_by-luminance = Luminanz
effect-displacement_map-vertical_by-lightness = Helligkeit
effect-displacement_map-vertical_by-saturation = Sättigung
effect-displacement_map-vertical_by-hue = Farbton
effect-displacement_map-vertical_by-off = Aus
effect-displacement_map-vertical = Vertikal, höchstens
effect-displacement_map-wrap = Am Rand umbrechen

effect-lens_distortion = Objektivverzerrung
effect-lens_distortion-field_of_view = Blickwinkel
effect-lens_distortion-reverse = Begradigen
effect-lens_distortion-along = Gemessen entlang
effect-lens_distortion-along-width = Breite
effect-lens_distortion-along-height = Höhe
effect-lens_distortion-along-diagonal = Diagonale
effect-lens_distortion-center = Mitte

effect-enlarge = Vergrößern mit Details
effect-enlarge-center = Mitte
effect-enlarge-scale = Skalierung
effect-enlarge-detail = Details
effect-enlarge-noise = Rauschen entfernen

effect-reshape = Umformen
effect-reshape-first = Erster Umriss
effect-reshape-second = Zweiter Umriss
effect-reshape-limit = Grenze
effect-reshape-amount = Stärke
effect-reshape-shift = Entlang des Umrisses verschieben

effect-smear = Verschmieren
effect-smear-part = Teil
effect-smear-way = Pfad
effect-smear-amount = Stärke
effect-smear-reach = Reichweite
effect-smear-turn = Drehung
effect-smear-size = Größe am Ende

effect-magnify = Lupe
effect-magnify-center = Mitte
effect-magnify-magnification = Vergrößerung
effect-magnify-size = Größe
effect-magnify-link = Wächst mit der Vergrößerung
effect-magnify-link-none = Nichts
effect-magnify-link-size = Größe
effect-magnify-link-size_and_feather = Größe und weiche Kante
effect-magnify-shape = Form
effect-magnify-shape-circle = Kreis
effect-magnify-shape-square = Quadrat
effect-magnify-feather = Weiche Kante
effect-magnify-opacity = Deckkraft
effect-magnify-blend = Mischmodus
effect-magnify-blend-normal = Normal
effect-magnify-blend-darken = Abdunkeln
effect-magnify-blend-multiply = Multiplizieren
effect-magnify-blend-color_burn = Farbig nachbelichten
effect-magnify-blend-linear_burn = Linear nachbelichten
effect-magnify-blend-darker_color = Dunklere Farbe
effect-magnify-blend-add = Addieren
effect-magnify-blend-lighten = Aufhellen
effect-magnify-blend-screen = Negativ multiplizieren
effect-magnify-blend-color_dodge = Farbig abwedeln
effect-magnify-blend-lighter_color = Hellere Farbe
effect-magnify-blend-overlay = Ineinanderkopieren
effect-magnify-blend-soft_light = Weiches Licht
effect-magnify-blend-hard_light = Hartes Licht
effect-magnify-blend-linear_light = Lineares Licht
effect-magnify-blend-vivid_light = Strahlendes Licht
effect-magnify-blend-pin_light = Lichtpunkt
effect-magnify-blend-hard_mix = Hart mischen
effect-magnify-blend-difference = Differenz
effect-magnify-blend-exclusion = Ausschluss
effect-magnify-blend-subtract = Subtrahieren
effect-magnify-blend-divide = Dividieren
effect-magnify-blend-hue = Farbton
effect-magnify-blend-saturation = Sättigung
effect-magnify-blend-color = Farbe
effect-magnify-blend-luminosity = Luminanz

effect-polar = Polarkoordinaten
effect-polar-kind = Umwandlung
effect-polar-kind-to_disc = Ebene zu Scheibe
effect-polar-kind-to_flat = Scheibe zu Ebene
effect-polar-amount = Stärke

effect-ripple = Wellenringe
effect-ripple-center = Mitte
effect-ripple-radius = Radius
effect-ripple-kind = Typ
effect-ripple-kind-straight = Gerade
effect-ripple-kind-round = Mit Wirbel
effect-ripple-width = Wellenbreite
effect-ripple-height = Wellenhöhe
effect-ripple-phase = Phase

# For film from a camera that takes a picture row by row: what moves leans over.
effect-rolling_shutter = Rolling-Shutter-Korrektur
effect-rolling_shutter-rate = Zeit von erster bis letzter Zeile
effect-rolling_shutter-scan = Letzte Zeile ist
effect-rolling_shutter-scan-down = Unten
effect-rolling_shutter-scan-up = Oben
effect-rolling_shutter-scan-right = Rechts
effect-rolling_shutter-scan-left = Links
effect-rolling_shutter-method = Korrigieren nach
effect-rolling_shutter-method-camera = Kamerabewegung
effect-rolling_shutter-method-pixels = Bewegung jedes Pixels
effect-rolling_shutter-fill = Ränder füllen

effect-spherize = Kugel
effect-spherize-center = Mitte
effect-spherize-radius = Radius
effect-spherize-amount = Stärke

effect-turbulent_displace = Turbulente Verschiebung
effect-turbulent_displace-kind = Typ
effect-turbulent_displace-kind-turbulent = Turbulent
effect-turbulent_displace-kind-twist = Verdrehung
effect-turbulent_displace-kind-bulge = Wölbung
effect-turbulent_displace-kind-horizontal = Horizontal
effect-turbulent_displace-kind-vertical = Vertikal
effect-turbulent_displace-amount = Stärke
effect-turbulent_displace-size = Größe
effect-turbulent_displace-offset = Versatz
effect-turbulent_displace-complexity = Komplexität
effect-turbulent_displace-evolution = Entwicklung
effect-turbulent_displace-seed = Zufallswert
effect-turbulent_displace-pin = Feste Ränder
effect-turbulent_displace-pin-none = Keine
effect-turbulent_displace-pin-all = Alle
effect-turbulent_displace-pin-sides = Links und rechts
effect-turbulent_displace-pin-top_bottom = Oben und unten
effect-turbulent_displace-pin-left = Links
effect-turbulent_displace-pin-top = Oben
effect-turbulent_displace-pin-right = Rechts
effect-turbulent_displace-pin-bottom = Unten

effect-twirl = Strudel
effect-twirl-center = Mitte
effect-twirl-radius = Radius
effect-twirl-angle = Winkel

effect-wave = Welle
effect-wave-kind = Typ
effect-wave-kind-sine = Sinus
effect-wave-kind-triangle = Dreieck
effect-wave-kind-square = Rechteck
effect-wave-kind-sawtooth = Sägezahn
effect-wave-kind-circles = Halbkreise
effect-wave-kind-noise = Zufällig
effect-wave-height = Wellenhöhe
effect-wave-width = Wellenbreite
effect-wave-direction = Richtung
effect-wave-phase = Phase
effect-wave-pin = Feste Ränder
effect-wave-pin-none = Keine
effect-wave-pin-all = Alle
effect-wave-pin-sides = Links und rechts
effect-wave-pin-top_bottom = Oben und unten
effect-wave-pin-left = Links
effect-wave-pin-top = Oben
effect-wave-pin-right = Rechts
effect-wave-pin-bottom = Unten

effect-beam = Strahl
effect-beam-start = Anfang
effect-beam-end = Ende
effect-beam-length = Länge
effect-beam-time = Zeit
effect-beam-start_width = Breite am Anfang
effect-beam-end_width = Breite am Ende
effect-beam-softness = Weichheit
effect-beam-inside = Innenfarbe
effect-beam-outside = Randfarbe
effect-beam-blend = Zeichnen
effect-beam-blend-over = Über der Ebene
effect-beam-blend-inside = Nur auf der Ebene
effect-beam-blend-alone = Ohne die Ebene
effect-beam-amount = Stärke

effect-cells = Zellen
effect-cells-kind = Typ
effect-cells-kind-bubbles = Blasen
effect-cells-kind-borders = Grenzen
effect-cells-kind-plates = Platten
effect-cells-size = Größe
effect-cells-offset = Versatz
effect-cells-disorder = Unordnung
effect-cells-contrast = Kontrast
effect-cells-invert = Umkehren
effect-cells-evolution = Entwicklung
effect-cells-seed = Zufallswert
effect-cells-dark = Dunkle Farbe
effect-cells-bright = Helle Farbe
effect-cells-blend = Zeichnen
effect-cells-blend-over = Über der Ebene
effect-cells-blend-inside = Nur auf der Ebene
effect-cells-blend-alone = Ohne die Ebene
effect-cells-amount = Stärke

effect-checkerboard = Schachbrett
effect-checkerboard-anchor = Ankerpunkt
effect-checkerboard-width = Zellenbreite
effect-checkerboard-height = Zellenhöhe
effect-checkerboard-color = Farbe
effect-checkerboard-blend = Zeichnen
effect-checkerboard-blend-over = Über der Ebene
effect-checkerboard-blend-inside = Nur auf der Ebene
effect-checkerboard-blend-alone = Ohne die Ebene
effect-checkerboard-amount = Stärke

effect-ellipse = Ellipse
effect-ellipse-center = Mitte
effect-ellipse-width = Breite
effect-ellipse-height = Höhe
effect-ellipse-thickness = Ringstärke
effect-ellipse-feather = Weiche Kante
effect-ellipse-invert = Umkehren
effect-ellipse-color = Farbe
effect-ellipse-blend = Zeichnen
effect-ellipse-blend-over = Über der Ebene
effect-ellipse-blend-inside = Nur auf der Ebene
effect-ellipse-blend-alone = Ohne die Ebene
effect-ellipse-amount = Stärke

effect-grid = Gitter
effect-grid-anchor = Ankerpunkt
effect-grid-width = Zellenbreite
effect-grid-height = Zellenhöhe
effect-grid-border = Linienstärke
effect-grid-color = Farbe
effect-grid-blend = Zeichnen
effect-grid-blend-over = Über der Ebene
effect-grid-blend-inside = Nur auf der Ebene
effect-grid-blend-alone = Ohne die Ebene
effect-grid-amount = Stärke

effect-lens_flare = Blendenfleck
effect-lens_flare-light = Lichtquelle
effect-lens_flare-size = Größe
effect-lens_flare-brightness = Helligkeit
effect-lens_flare-color = Farbe
effect-lens_flare-rays = Strahlen
effect-lens_flare-turn = Drehung der Strahlen
effect-lens_flare-ghosts = Spiegelungen
effect-lens_flare-blend = Modus
effect-lens_flare-blend-add = Addieren
effect-lens_flare-blend-screen = Negativ multiplizieren
effect-lens_flare-blend-alone = Ohne die Ebene

effect-lightning = Blitz
effect-lightning-start = Anfang
effect-lightning-end = Ende
effect-lightning-amplitude = Ausschlag
effect-lightning-detail = Details
effect-lightning-branches = Verzweigungen
effect-lightning-width = Linienstärke
effect-lightning-glow = Leuchtradius
effect-lightning-core = Kernfarbe
effect-lightning-color = Leuchtfarbe
effect-lightning-evolution = Entwicklung
effect-lightning-seed = Zufallswert
effect-lightning-blend = Zeichnen
effect-lightning-blend-over = Über der Ebene
effect-lightning-blend-inside = Nur auf der Ebene
effect-lightning-blend-alone = Ohne die Ebene
effect-lightning-amount = Stärke

effect-mask_stroke = Maskenkontur
effect-mask_stroke-mask = Maske
effect-mask_stroke-in_turn = Masken nacheinander
effect-mask_stroke-color = Farbe
effect-mask_stroke-width = Breite
effect-mask_stroke-softness = Weichheit
effect-mask_stroke-spacing = Abstand der Tupfer
effect-mask_stroke-start = Anfang
effect-mask_stroke-end = Ende
effect-mask_stroke-blend = Zeichnen
effect-mask_stroke-blend-over = Über der Ebene
effect-mask_stroke-blend-inside = Nur auf der Ebene
effect-mask_stroke-blend-alone = Ohne die Ebene
effect-mask_stroke-blend-reveal = Deckt die Ebene auf
effect-mask_stroke-amount = Stärke

# Sound as a picture: how strong each pitch is, and the wave.
effect-sound_spectrum = Tonspektrum
effect-sound_spectrum-sound = Ton von
effect-sound_spectrum-channel = Kanal
effect-sound_spectrum-channel-both = Beide
effect-sound_spectrum-channel-left = Links
effect-sound_spectrum-channel-right = Rechts
effect-sound_spectrum-start = Anfang
effect-sound_spectrum-end = Ende
effect-sound_spectrum-form = Form
effect-sound_spectrum-form-line = Linie
effect-sound_spectrum-form-circle = Kreis um den Anfang
effect-sound_spectrum-form-mask = Entlang einer Maske
effect-sound_spectrum-mask = Maske
effect-sound_spectrum-style = Darstellung
effect-sound_spectrum-style-bars = Balken
effect-sound_spectrum-style-line = Linie
effect-sound_spectrum-style-dots = Punkte
effect-sound_spectrum-side = Seite
effect-sound_spectrum-side-both = Beide
effect-sound_spectrum-side-above = Oben
effect-sound_spectrum-side-below = Unten
effect-sound_spectrum-bars = Anzahl der Balken
effect-sound_spectrum-low = Tiefste Frequenz, Hz
effect-sound_spectrum-high = Höchste Frequenz, Hz
effect-sound_spectrum-scale = Frequenzen verteilen
effect-sound_spectrum-scale-octaves = Nach Oktaven
effect-sound_spectrum-scale-hertz = Gleichmäßig in Hertz
effect-sound_spectrum-range = Leisester Pegel, dB unter Vollpegel
effect-sound_spectrum-window = Gemittelt über, ms
effect-sound_spectrum-height = Höhe
effect-sound_spectrum-thickness = Dicke
effect-sound_spectrum-softness = Weichheit
effect-sound_spectrum-color = Farbe
effect-sound_spectrum-blend = Zeichnen
effect-sound_spectrum-blend-over = Über der Ebene
effect-sound_spectrum-blend-inside = Nur auf der Ebene
effect-sound_spectrum-blend-alone = Ohne die Ebene
effect-sound_spectrum-amount = Stärke
effect-sound_spectrum-color_end = Farbe bei voller Höhe

effect-sound_wave = Tonwellenform
effect-sound_wave-sound = Ton von
effect-sound_wave-channel = Kanal
effect-sound_wave-channel-both = Beide
effect-sound_wave-channel-left = Links
effect-sound_wave-channel-right = Rechts
effect-sound_wave-start = Anfang
effect-sound_wave-end = Ende
effect-sound_wave-form = Form
effect-sound_wave-form-line = Linie
effect-sound_wave-form-circle = Kreis um den Anfang
effect-sound_wave-form-mask = Entlang einer Maske
effect-sound_wave-mask = Maske
effect-sound_wave-style = Darstellung
effect-sound_wave-style-bars = Balken
effect-sound_wave-style-line = Linie
effect-sound_wave-style-dots = Punkte
effect-sound_wave-points = Anzahl der Punkte
effect-sound_wave-window = Gezeigte Länge, ms
effect-sound_wave-height = Höhe
effect-sound_wave-thickness = Dicke
effect-sound_wave-softness = Weichheit
effect-sound_wave-color = Farbe
effect-sound_wave-blend = Zeichnen
effect-sound_wave-blend-over = Über der Ebene
effect-sound_wave-blend-inside = Nur auf der Ebene
effect-sound_wave-blend-alone = Ohne die Ebene
effect-sound_wave-amount = Stärke

effect-color_key = Farb-Key
effect-color_key-color = Farbe
effect-color_key-tolerance = Toleranz
effect-color_key-softness = Weichheit
effect-color_key-invert = Nur diese Farbe
effect-color_key-shift = Verschieben
effect-color_key-edge_softness = Kantenweichheit
effect-color_key-sides = Ränder belassen
effect-color_key-view = Anzeigen
effect-color_key-view-result = Ergebnis
effect-color_key-view-matte = Was bleibt

effect-cryptomatte = Matte aus Objekten
effect-cryptomatte-layer = Ebene mit Objekten (Keine: diese)
effect-cryptomatte-group = Gruppe
effect-cryptomatte-objects = Objekte
effect-cryptomatte-invert = Umkehren
effect-cryptomatte-view = Anzeigen
effect-cryptomatte-view-result = Ergebnis
effect-cryptomatte-view-matte = Was bleibt
effect-cryptomatte-view-colours = Alle Objekte in Farben

effect-difference_key = Differenz-Key
effect-difference_key-map = Vergleichen mit
effect-difference_key-place = Lage der Ebene
effect-difference_key-place-stretched = Auf die Ebene gestreckt
effect-difference_key-place-in_place = An ihrem Platz
effect-difference_key-tolerance = Toleranz
effect-difference_key-softness = Weichheit
effect-difference_key-invert = Gleiches behalten
effect-difference_key-shift = Verschieben
effect-difference_key-edge_softness = Kantenweichheit
effect-difference_key-sides = Ränder belassen
effect-difference_key-view = Anzeigen
effect-difference_key-view-result = Ergebnis
effect-difference_key-view-matte = Was bleibt

effect-luma_key = Helligkeits-Key
effect-luma_key-channel = Nach
effect-luma_key-channel-lightness = Helligkeit
effect-luma_key-channel-red = Rot
effect-luma_key-channel-green = Grün
effect-luma_key-channel-blue = Blau
effect-luma_key-low = Behalten ab
effect-luma_key-low_softness = Unten weich
effect-luma_key-high = Behalten bis
effect-luma_key-high_softness = Oben weich
effect-luma_key-invert = Umkehren
effect-luma_key-shift = Verschieben
effect-luma_key-edge_softness = Kantenweichheit
effect-luma_key-sides = Ränder belassen
effect-luma_key-view = Anzeigen
effect-luma_key-view-result = Ergebnis
effect-luma_key-view-matte = Was bleibt

effect-range_key = Farbbereich-Key
effect-range_key-hue = Farbton
effect-range_key-hue_width = Farbtonbreite
effect-range_key-saturation_low = Sättigung ab
effect-range_key-saturation_high = Sättigung bis
effect-range_key-brightness_low = Helligkeit ab
effect-range_key-brightness_high = Helligkeit bis
effect-range_key-softness = Weichheit
effect-range_key-invert = Nur dieser Bereich
effect-range_key-shift = Verschieben
effect-range_key-edge_softness = Kantenweichheit
effect-range_key-sides = Ränder belassen
effect-range_key-view = Anzeigen
effect-range_key-view-result = Ergebnis
effect-range_key-view-matte = Was bleibt

effect-screen_key = Greenscreen-Key
effect-screen_key-color = Hintergrund
effect-screen_key-protect = Farbschutz
effect-screen_key-gain = Stärke
effect-screen_key-edge = Kantenbreite
effect-screen_key-clip_black = Transparent bis
effect-screen_key-clip_white = Deckend ab
effect-screen_key-shift = Verschieben
effect-screen_key-edge_softness = Kantenweichheit
effect-screen_key-sides = Ränder belassen
effect-screen_key-view = Anzeigen
effect-screen_key-view-result = Ergebnis
effect-screen_key-view-matte = Was bleibt

effect-spill = Spill entfernen
effect-spill-color = Hintergrund
effect-spill-amount = Stärke
effect-spill-protect = Farbschutz
effect-spill-keep_light = Luminanz erhalten
effect-spill-tint = Farbe des Lichts

effect-fractal_noise = Fraktales Rauschen
effect-fractal_noise-kind = Typ
effect-fractal_noise-kind-basic = Einfach
effect-fractal_noise-kind-turbulent = Turbulent
effect-fractal_noise-kind-ridged = Grate
effect-fractal_noise-invert = Umkehren
effect-fractal_noise-contrast = Kontrast
effect-fractal_noise-brightness = Helligkeit
effect-fractal_noise-size = Größe
effect-fractal_noise-stretch = Dehnung
effect-fractal_noise-rotation = Drehung
effect-fractal_noise-offset = Versatz
effect-fractal_noise-complexity = Komplexität
effect-fractal_noise-influence = Detailstärke
effect-fractal_noise-detail = Detailgröße
effect-fractal_noise-evolution = Entwicklung
effect-fractal_noise-cycle = Zyklus in Umdr.
effect-fractal_noise-seed = Zufallswert
effect-fractal_noise-amount = Stärke

effect-dust_and_scratches = Staub und Kratzer
effect-dust_and_scratches-radius = Radius
effect-dust_and_scratches-threshold = Schwellenwert

effect-grain = Korn hinzufügen
effect-grain-amount = Stärke
effect-grain-size = Größe
effect-grain-color = Farbigkeit
effect-grain-shadows = Tiefen
effect-grain-midtones = Mitteltöne
effect-grain-highlights = Lichter
effect-grain-moves = In jedem Frame neu
effect-grain-seed = Zufallswert

effect-match_grain = Korn angleichen
effect-match_grain-like = Korn wie
effect-match_grain-place = Position
effect-match_grain-place-stretched = Auf die Ebene gestreckt
effect-match_grain-place-in_place = Wie in der Komposition
effect-match_grain-amount = Stärke
effect-match_grain-color = Farbigkeit
effect-match_grain-moves = In jedem Frame neu
effect-match_grain-seed = Zufallswert

effect-median = Median
effect-median-radius = Radius
effect-median-alpha = Auch Alpha

effect-noise = Rauschen
effect-noise-amount = Stärke
effect-noise-kind = Typ
effect-noise-kind-even = Gleichmäßig
effect-noise-kind-bell = Nach Gauß
effect-noise-color = Farbig
effect-noise-moves = In jedem Frame neu
effect-noise-seed = Zufallswert

effect-remove_grain = Korn entfernen
effect-remove_grain-amount = Helligkeitskorn
effect-remove_grain-color = Farbkorn
effect-remove_grain-frames = Nachbarframes nutzen
effect-remove_grain-view = Anzeigen
effect-remove_grain-view-result = Ergebnis
effect-remove_grain-view-grain = Was entfernt wird

effects-no-layer = Keine
effects-no-objects = Keine Objekte in der Datei
effects-this-layer = Diese Ebene
effects-all-masks = Alle Masken
effects-no-mask = Keine Maske
effects-no-masks = Noch keine Masken
effects-mask-gone = Gelöschte Maske
effects-is-on = Ein
effects-off = Aus
effects-names-hint = Einer pro Zeile

effect-angle_control = Winkelsteuerung
effect-angle_control-angle = Winkel

effect-checkbox_control = Kontrollkästchen-Steuerung
effect-checkbox_control-checkbox = Kontrollkästchen

effect-color_control = Farbsteuerung
effect-color_control-color = Farbe

effect-dropdown_menu_control = Menüsteuerung
effect-dropdown_menu_control-menu = Menü
effect-dropdown_menu_control-items = Einträge

effect-layer_control = Ebenensteuerung
effect-layer_control-layer = Ebene

effect-point_control = Punktsteuerung
effect-point_control-point = Punkt

effect-slider_control = Reglersteuerung
effect-slider_control-slider = Regler

effect-channels = Kanäle tauschen
effect-channels-red = Rot von
effect-channels-red-red = Rot
effect-channels-red-green = Grün
effect-channels-red-blue = Blau
effect-channels-red-alpha = Deckkraft
effect-channels-red-lightness = Helligkeit
effect-channels-red-other_red = Rot der anderen
effect-channels-red-other_green = Grün der anderen
effect-channels-red-other_blue = Blau der anderen
effect-channels-red-other_alpha = Deckkraft der anderen
effect-channels-red-other_lightness = Helligkeit der anderen
effect-channels-red-full = Voll
effect-channels-red-none = Leer
effect-channels-green = Grün von
effect-channels-green-red = Rot
effect-channels-green-green = Grün
effect-channels-green-blue = Blau
effect-channels-green-alpha = Deckkraft
effect-channels-green-lightness = Helligkeit
effect-channels-green-other_red = Rot der anderen
effect-channels-green-other_green = Grün der anderen
effect-channels-green-other_blue = Blau der anderen
effect-channels-green-other_alpha = Deckkraft der anderen
effect-channels-green-other_lightness = Helligkeit der anderen
effect-channels-green-full = Voll
effect-channels-green-none = Leer
effect-channels-blue = Blau von
effect-channels-blue-red = Rot
effect-channels-blue-green = Grün
effect-channels-blue-blue = Blau
effect-channels-blue-alpha = Deckkraft
effect-channels-blue-lightness = Helligkeit
effect-channels-blue-other_red = Rot der anderen
effect-channels-blue-other_green = Grün der anderen
effect-channels-blue-other_blue = Blau der anderen
effect-channels-blue-other_alpha = Deckkraft der anderen
effect-channels-blue-other_lightness = Helligkeit der anderen
effect-channels-blue-full = Voll
effect-channels-blue-none = Leer
effect-channels-alpha = Deckkraft von
effect-channels-alpha-red = Rot
effect-channels-alpha-green = Grün
effect-channels-alpha-blue = Blau
effect-channels-alpha-alpha = Deckkraft
effect-channels-alpha-lightness = Helligkeit
effect-channels-alpha-other_red = Rot der anderen
effect-channels-alpha-other_green = Grün der anderen
effect-channels-alpha-other_blue = Blau der anderen
effect-channels-alpha-other_alpha = Deckkraft der anderen
effect-channels-alpha-other_lightness = Helligkeit der anderen
effect-channels-alpha-full = Voll
effect-channels-alpha-none = Leer
effect-channels-map = Andere Ebene
effect-channels-place = Lage der Ebene
effect-channels-place-stretched = Auf die Ebene gestreckt
effect-channels-place-in_place = An ihrem Platz

effect-channel_space = Kanäle als Farbton oder Helligkeit
effect-channel_space-space = Kanäle werden zu
effect-channel_space-space-hsl = Farbton, Sättigung, Helligkeit
effect-channel_space-space-hsv = Farbton, Sättigung, Wert
effect-channel_space-space-yuv = YUV
effect-channel_space-back = Zurück zu Rot, Grün, Blau

effect-invert = Invertieren
effect-invert-channel = Kanal
effect-invert-channel-rgb = Alle Farben
effect-invert-channel-red = Rot
effect-invert-channel-green = Grün
effect-invert-channel-blue = Blau
effect-invert-channel-alpha = Deckkraft
effect-invert-channel-lightness = Helligkeit
effect-invert-amount = Stärke

effect-layer_matte = Matte aus Ebene
effect-layer_matte-map = Ebene (Keine: diese)
effect-layer_matte-place = Lage der Ebene
effect-layer_matte-place-stretched = Auf die Ebene gestreckt
effect-layer_matte-place-in_place = An ihrem Platz
effect-layer_matte-channel = Matte nach
effect-layer_matte-channel-alpha = Deckkraft
effect-layer_matte-channel-lightness = Helligkeit
effect-layer_matte-channel-red = Rot
effect-layer_matte-channel-green = Grün
effect-layer_matte-channel-blue = Blau
effect-layer_matte-invert = Umgekehrt
effect-layer_matte-keep_own = Alpha erhalten

effect-unmult = Schwarz entfernen
effect-unmult-black = Schwarz bis

effect-matte_clean = Matte säubern
effect-matte_clean-clip_black = Transparent bis
effect-matte_clean-clip_white = Deckend ab
effect-matte_clean-specks = Punkte weg bis
effect-matte_clean-holes = Löcher zu bis
effect-matte_clean-view = Anzeigen
effect-matte_clean-view-result = Ergebnis
effect-matte_clean-view-matte = Matte

effect-matte_edge = Mattenkante
effect-matte_edge-shift = Verschieben
effect-matte_edge-softness = Weichheit
effect-matte_edge-second_shift = Danach nochmals verschieben
effect-matte_edge-sides = Ränder belassen
effect-matte_edge-view = Anzeigen
effect-matte_edge-view-result = Ergebnis
effect-matte_edge-view-matte = Matte

effect-matte_steady = Matte beruhigen
effect-matte_steady-frames = Bilder zu jeder Seite
effect-matte_steady-amount = Stärke
effect-matte_steady-limit = Größtes Zittern
effect-matte_steady-view = Anzeigen
effect-matte_steady-view-result = Ergebnis
effect-matte_steady-view-matte = Matte

# Echoes come after the layer, or before it if the seconds are negative.
effect-echo = Echo
effect-echo-delay = Abstand (s)
effect-echo-count = Anzahl
effect-echo-strength = Erste Stärke
effect-echo-fade = Abnahme
effect-echo-mode = Anordnung
effect-echo-mode-behind = Hinter der Ebene
effect-echo-mode-in_front = Vor der Ebene
effect-echo-mode-add = Addieren
effect-echo-mode-screen = Negativ multiplizieren
effect-echo-mode-lighter = Das Hellere
effect-echo-mode-darker = Das Dunklere
effect-echo-mode-average = Mittelwert

# Choppy movement: fewer pictures a second than the composition has.
# For film that was shot with a short exposure, or drawn.
effect-motion_trail = Bewegungsunschärfe aus dem Bild
effect-motion_trail-shutter = Verschlusswinkel

effect-posterize_time = Ruckelnde Bewegung
effect-posterize_time-rate = Bilder/s

effect-time_displacement = Zeitliche Verschiebung
effect-time_displacement-map = Kartenebene (Keine: diese)
effect-time_displacement-place = Lage der Karte
effect-time_displacement-place-stretched = Auf die Ebene gestreckt
effect-time_displacement-place-in_place = An ihrem Platz
effect-time_displacement-time = Sekunden S/W
effect-time_displacement-steps = Momente/s
effect-time_displacement-mix = Überblenden
