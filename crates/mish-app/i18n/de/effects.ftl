# SPDX-License-Identifier: GPL-3.0-only
# Effects: effect-<effect> is its name, effect-<effect>-<parameter> that of a parameter, and
# with -<item> after it that of a choice in a menu.

effects-category-blur = Weich- und Scharfzeichnen
effects-category-channel = Kanäle
effects-category-color = Farbe
effects-category-control = Ausdruckssteuerung
effects-category-distort = Verzerren
effects-category-generate = Generieren
effects-category-noise = Rauschen und Korn
effects-category-stylize = Stilisieren
effects-category-transition = Übergänge

effects-search = Effekte und Vorlagen suchen
effects-presets = Meine Vorlagen
effects-apply = Auf ausgewählte Ebenen anwenden
effects-add = Effekt hinzufügen
effects-on = Effekt ist an
effects-reset = Zurücksetzen
effects-pick-layer = Wählen Sie eine Ebene mit Bild
effects-none = Keine Effekte
effects-none-hint = Ziehen Sie einen hierher oder fügen Sie ihn mit dem Plus hinzu
effects-no-picture = Diese Ebene hat kein Bild, das sich ändern ließe, aber sie kann Steuerungen für Ausdrücke haben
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

effect-magnify = Lupe
effect-magnify-center = Mitte
effect-magnify-magnification = Vergrößerung
effect-magnify-size = Größe
effect-magnify-shape = Form
effect-magnify-shape-circle = Kreis
effect-magnify-shape-square = Quadrat
effect-magnify-feather = Weiche Kante
effect-magnify-opacity = Deckkraft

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

effects-no-layer = Keine
effects-this-layer = Diese Ebene
effects-all-masks = Alle Masken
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
