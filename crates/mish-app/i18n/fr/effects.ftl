# SPDX-License-Identifier: GPL-3.0-only
# Effects: effect-<effect> is its name, effect-<effect>-<parameter> that of a parameter, and
# with -<item> after it that of a choice in a menu.

effects-category-blur = Flou et netteté
effects-category-channel = Couches
effects-category-color = Couleur
effects-category-control = Contrôles pour expressions
effects-category-distort = Distorsion
effects-category-generate = Génération
effects-category-key = Incrustation
effects-category-noise = Bruit et grain
effects-category-stylize = Stylisation
effects-category-time = Temps
effects-category-transition = Transitions

effects-search = Rechercher des effets et des préréglages
effects-presets = Mes préréglages
effects-apply = Appliquer aux calques sélectionnés
effects-add = Ajouter un effet
effects-on = L’effet est actif
pick-color = Prélever une couleur dans l’image
pick-objects = Choisir des objets dans l’image
effects-reset = Réinitialiser
effects-pick-layer = Sélectionnez un calque avec une image
effects-none = Aucun effet
effects-none-hint = Faites-en glisser un ici ou ajoutez-le avec le plus
effects-no-picture = Ce calque n’a pas d’image à modifier, mais il peut avoir des contrôles pour expressions
effects-only-sound = Ce calque n’a que du son. Pour le voir, ajoutez « Spectre sonore » ou « Onde sonore » depuis Génération, ou des contrôles pour expressions
effects-locked = Le calque est verrouillé
effects-unknown = Cette version du programme n’a pas cet effet. Il reste tel quel dans le projet
effects-preset-title = Enregistrer le préréglage
effects-preset-replaces = Remplace le préréglage du même nom
effects-preset-saved = Préréglage enregistré : { $name }
effects-preset-failed = Impossible de modifier le préréglage : { $why }
effects-delete-preset = Supprimer le préréglage
effects-delete-for-good = Supprimer définitivement
effects-broken-presets = { $n ->
    [one] { $n } fichier de préréglage est illisible
   *[other] { $n } fichiers de préréglage sont illisibles
}

curve-add = Ajouter un point
curve-point = Point { $n }
curve-input = Entrée
curve-output = Sortie
curve-delete = Supprimer le point
curve-straight = Redresser

table-choose = Choisir un fichier…
table-missing = { $file } est introuvable, l’effet ne change rien
table-unreadable = { $file } n’est pas lisible comme LUT, l’effet ne change rien

effect-box_blur = Flou carré
effect-box_blur-radius = Rayon
effect-box_blur-iterations = Répétitions
effect-box_blur-directions = Directions
effect-box_blur-directions-both = Les deux
effect-box_blur-directions-across = Horizontale
effect-box_blur-directions-down = Verticale
effect-box_blur-keep_shape = Garder le bord

effect-channel_blur = Flou par couche
effect-channel_blur-red = Rayon du rouge
effect-channel_blur-green = Rayon du vert
effect-channel_blur-blue = Rayon du bleu
effect-channel_blur-alpha = Rayon de l’opacité
effect-channel_blur-directions = Directions
effect-channel_blur-directions-both = Les deux
effect-channel_blur-directions-across = Horizontale
effect-channel_blur-directions-down = Verticale

effect-directional_blur = Flou directionnel
effect-directional_blur-direction = Direction
effect-directional_blur-length = Longueur

effect-gaussian_blur = Flou gaussien
effect-gaussian_blur-radius = Rayon
effect-gaussian_blur-directions = Directions
effect-gaussian_blur-directions-both = Les deux
effect-gaussian_blur-directions-across = Horizontale
effect-gaussian_blur-directions-down = Verticale
effect-gaussian_blur-keep_shape = Garder le bord

effect-lens_blur = Flou d’objectif
effect-lens_blur-radius = Rayon
effect-lens_blur-shape = Forme de l’iris
effect-lens_blur-shape-circle = Cercle
effect-lens_blur-shape-three = 3 lamelles
effect-lens_blur-shape-four = 4 lamelles
effect-lens_blur-shape-five = 5 lamelles
effect-lens_blur-shape-six = 6 lamelles
effect-lens_blur-shape-seven = 7 lamelles
effect-lens_blur-shape-eight = 8 lamelles
effect-lens_blur-rotation = Rotation
effect-lens_blur-roundness = Arrondi
effect-lens_blur-highlights = Gain des clairs
effect-lens_blur-threshold = Seuil des clairs
effect-lens_blur-map = Carte de profondeur
effect-lens_blur-place = Place de la carte
effect-lens_blur-place-stretched = Étirée sur le calque
effect-lens_blur-place-in_place = À sa place
effect-lens_blur-focus = Profondeur nette

effect-map_blur = Flou selon une carte
effect-map_blur-radius = Rayon
effect-map_blur-map = Calque de carte
effect-map_blur-place = Place de la carte
effect-map_blur-place-stretched = Étirée sur le calque
effect-map_blur-place-in_place = À sa place
effect-map_blur-invert = Flouter le sombre

effect-sharpen = Netteté
effect-sharpen-amount = Quantité
effect-sharpen-radius = Rayon
effect-sharpen-threshold = Seuil

effect-spin_blur = Flou rotatif
effect-spin_blur-center = Centre
effect-spin_blur-angle = Angle

effect-surface_blur = Flou préservant les contours
effect-surface_blur-radius = Rayon
effect-surface_blur-threshold = Seuil
effect-surface_blur-view = Affichage
effect-surface_blur-view-picture = Image
effect-surface_blur-view-edges = Contours
effect-surface_blur-view-both = Contours sur l’image

effect-zoom_blur = Flou de zoom
effect-zoom_blur-center = Centre
effect-zoom_blur-amount = Quantité

effect-color_balance = Balance des couleurs
effect-color_balance-shadow_red = Ombres : Rouge
effect-color_balance-shadow_green = Ombres : Vert
effect-color_balance-shadow_blue = Ombres : Bleu
effect-color_balance-middle_red = Moyens : Rouge
effect-color_balance-middle_green = Moyens : Vert
effect-color_balance-middle_blue = Moyens : Bleu
effect-color_balance-light_red = Clairs : Rouge
effect-color_balance-light_green = Clairs : Vert
effect-color_balance-light_blue = Clairs : Bleu
effect-color_balance-keep_light = Préserver la luminosité

effect-curves = Courbes
effect-curves-all = Toutes les couleurs
effect-curves-red = Rouge
effect-curves-green = Vert
effect-curves-blue = Bleu
effect-curves-alpha = Alpha

effect-exposure = Exposition
effect-exposure-stops = Diaphragmes
effect-exposure-offset = Décalage
effect-exposure-gamma = Gamma

effect-hue_saturation = Teinte/Saturation
effect-hue_saturation-range = Couleurs
effect-hue_saturation-range-all = Toutes
effect-hue_saturation-range-reds = Rouges
effect-hue_saturation-range-yellows = Jaunes
effect-hue_saturation-range-greens = Verts
effect-hue_saturation-range-cyans = Cyans
effect-hue_saturation-range-blues = Bleus
effect-hue_saturation-range-magentas = Magentas
effect-hue_saturation-hue = Teinte
effect-hue_saturation-saturation = Saturation
effect-hue_saturation-lightness = Clarté
effect-hue_saturation-colorize = Redéfinir

effect-levels = Niveaux
effect-levels-channel = Couche
effect-levels-channel-all = Toutes les couleurs
effect-levels-channel-red = Rouge
effect-levels-channel-green = Vert
effect-levels-channel-blue = Bleu
effect-levels-channel-alpha = Alpha
effect-levels-black = Noir en entrée
effect-levels-white = Blanc en entrée
effect-levels-gamma = Gamma
effect-levels-out_black = Noir en sortie
effect-levels-out_white = Blanc en sortie
effect-levels-clip_black = Écrêter le noir
effect-levels-clip_white = Écrêter le blanc

effect-lut = Appliquer une LUT
effect-lut-file = Fichier
effect-lut-amount = Quantité

effect-photo_filter = Filtre photo
effect-photo_filter-color = Couleur
effect-photo_filter-density = Densité
effect-photo_filter-keep_light = Préserver la luminosité

effect-tint = Teinter
effect-tint-black = Le noir devient
effect-tint-white = Le blanc devient
effect-tint-amount = Quantité

effect-tritone = Trois tons
effect-tritone-shadows = Tons foncés
effect-tritone-middle = Tons moyens
effect-tritone-highlights = Tons clairs
effect-tritone-amount = Quantité

effect-fill = Remplissage
effect-fill-color = Couleur
effect-fill-amount = Quantité

effect-four_colors = Dégradé à 4 couleurs
effect-four_colors-point_1 = Point 1
effect-four_colors-color_1 = Couleur 1
effect-four_colors-point_2 = Point 2
effect-four_colors-color_2 = Couleur 2
effect-four_colors-point_3 = Point 3
effect-four_colors-color_3 = Couleur 3
effect-four_colors-point_4 = Point 4
effect-four_colors-color_4 = Couleur 4
effect-four_colors-softness = Douceur
effect-four_colors-scatter = Dispersion
effect-four_colors-amount = Quantité

effect-gradient = Dégradé
effect-gradient-start = Début
effect-gradient-start_color = Couleur de début
effect-gradient-end = Fin
effect-gradient-end_color = Couleur de fin
effect-gradient-shape = Forme
effect-gradient-shape-linear = Dégradé linéaire
effect-gradient-shape-radial = Dégradé radial
effect-gradient-scatter = Dispersion
effect-gradient-amount = Quantité

effect-drop_shadow = Ombre portée
effect-drop_shadow-color = Couleur
effect-drop_shadow-opacity = Opacité
effect-drop_shadow-direction = Direction
effect-drop_shadow-distance = Distance
effect-drop_shadow-softness = Douceur
effect-drop_shadow-only = Ombre seule

effect-glow = Lueur
effect-glow-threshold = Seuil
effect-glow-radius = Rayon
effect-glow-intensity = Intensité
effect-glow-colors = Couleurs
effect-glow-colors-own = Du calque
effect-glow-colors-chosen = Choisie
effect-glow-color = Couleur
effect-glow-mode = Mode
effect-glow-mode-add = Ajouter
effect-glow-mode-screen = Superposition
effect-glow-only = Lueur seule

effect-mirror = Miroir
effect-mirror-center = Centre
effect-mirror-angle = Angle

effect-offset = Décalage
effect-offset-center = Nouveau centre
effect-offset-original = Part d’original

effect-gradient_wipe = Volet dégradé
effect-gradient_wipe-completion = Progression
effect-gradient_wipe-softness = Douceur
effect-gradient_wipe-invert = Clairs d’abord
effect-gradient_wipe-map = Calque de carte
effect-gradient_wipe-place = Place de la carte
effect-gradient_wipe-place-stretched = Étirée sur le calque
effect-gradient_wipe-place-in_place = À sa place

effect-linear_wipe = Volet linéaire
effect-linear_wipe-completion = Progression
effect-linear_wipe-angle = Direction
effect-linear_wipe-feather = Contour progressif

effect-radial_wipe = Volet radial
effect-radial_wipe-completion = Progression
effect-radial_wipe-start = Angle de départ
effect-radial_wipe-center = Centre
effect-radial_wipe-way = Sens
effect-radial_wipe-way-clockwise = Sens horaire
effect-radial_wipe-way-counterclockwise = Sens antihoraire
effect-radial_wipe-way-both = Dans les deux sens
effect-radial_wipe-feather = Contour progressif

effect-motion_tile = Pavage
effect-motion_tile-center = Centre du pavé
effect-motion_tile-tile_width = Largeur du pavé
effect-motion_tile-tile_height = Hauteur du pavé
effect-motion_tile-output_width = Largeur sortie
effect-motion_tile-output_height = Hauteur sortie
effect-motion_tile-mirror = Bords en miroir
effect-motion_tile-phase = Phase
effect-motion_tile-rows = Décaler rangées

effect-transform = Transformation
effect-transform-anchor = Point d’ancrage
effect-transform-position = Position
effect-transform-uniform = Proportionnel
effect-transform-scale = Échelle
effect-transform-scale_width = Échelle largeur
effect-transform-skew = Inclinaison
effect-transform-skew_axis = Axe d’inclinaison
effect-transform-rotation = Rotation
effect-transform-opacity = Opacité

effect-bend = Courbure
effect-bend-kind = Forme
effect-bend-kind-arc = Arc
effect-bend-kind-arc_lower = Bord inférieur
effect-bend-kind-arc_upper = Bord supérieur
effect-bend-kind-arch = Voûte
effect-bend-kind-bulge = Tonneau
effect-bend-kind-flag = Drapeau
effect-bend-kind-wave = Onde intérieure
effect-bend-kind-fish = Poisson
effect-bend-kind-rise = Montée
effect-bend-kind-inflate = Gonfler
effect-bend-kind-squeeze = Serrer
effect-bend-kind-shell_lower = Coquille, bord inférieur
effect-bend-kind-shell_upper = Coquille, bord supérieur
effect-bend-axis = Le long de
effect-bend-axis-across = La largeur
effect-bend-axis-down = La hauteur
effect-bend-bend = Force
effect-bend-horizontal = Vers le côté
effect-bend-vertical = Vers l’arrière

effect-bulge = Renflement
effect-bulge-center = Centre
effect-bulge-horizontal = Rayon horizontal
effect-bulge-vertical = Rayon vertical
effect-bulge-amount = Quantité

effect-corner_pin = Épingler les coins
effect-corner_pin-upper_left = En haut à gauche
effect-corner_pin-upper_right = En haut à droite
effect-corner_pin-lower_left = En bas à gauche
effect-corner_pin-lower_right = En bas à droite

effect-displacement_map = Carte de déplacement
effect-displacement_map-map = Calque de carte
effect-displacement_map-place = Place de la carte
effect-displacement_map-place-stretched = Étirée sur le calque
effect-displacement_map-place-in_place = À sa place
effect-displacement_map-horizontal_by = Horizontal selon
effect-displacement_map-horizontal_by-red = Rouge
effect-displacement_map-horizontal_by-green = Vert
effect-displacement_map-horizontal_by-blue = Bleu
effect-displacement_map-horizontal_by-alpha = Alpha
effect-displacement_map-horizontal_by-luminance = Luminance
effect-displacement_map-horizontal_by-lightness = Clarté
effect-displacement_map-horizontal_by-saturation = Saturation
effect-displacement_map-horizontal_by-hue = Teinte
effect-displacement_map-horizontal_by-off = Désactivé
effect-displacement_map-horizontal = Horizontal, au plus
effect-displacement_map-vertical_by = Vertical selon
effect-displacement_map-vertical_by-red = Rouge
effect-displacement_map-vertical_by-green = Vert
effect-displacement_map-vertical_by-blue = Bleu
effect-displacement_map-vertical_by-alpha = Alpha
effect-displacement_map-vertical_by-luminance = Luminance
effect-displacement_map-vertical_by-lightness = Clarté
effect-displacement_map-vertical_by-saturation = Saturation
effect-displacement_map-vertical_by-hue = Teinte
effect-displacement_map-vertical_by-off = Désactivé
effect-displacement_map-vertical = Vertical, au plus
effect-displacement_map-wrap = Reprendre au bord opposé

effect-lens_distortion = Distorsion d’objectif
effect-lens_distortion-field_of_view = Champ de vision
effect-lens_distortion-reverse = Redresser
effect-lens_distortion-along = Mesuré selon
effect-lens_distortion-along-width = Largeur
effect-lens_distortion-along-height = Hauteur
effect-lens_distortion-along-diagonal = Diagonale
effect-lens_distortion-center = Centre

effect-enlarge = Agrandir avec détails
effect-enlarge-center = Centre
effect-enlarge-scale = Échelle
effect-enlarge-detail = Détails
effect-enlarge-noise = Retirer le bruit

effect-reshape = Changer de contour
effect-reshape-first = Premier contour
effect-reshape-second = Second contour
effect-reshape-limit = Limite
effect-reshape-amount = Quantité
effect-reshape-shift = Décaler le long du contour

effect-smear = Étaler
effect-smear-part = Partie
effect-smear-way = Tracé
effect-smear-amount = Quantité
effect-smear-reach = Portée
effect-smear-turn = Rotation
effect-smear-size = Taille à la fin

effect-magnify = Loupe
effect-magnify-center = Centre
effect-magnify-magnification = Grossissement
effect-magnify-size = Taille
effect-magnify-link = Croît avec le grossissement
effect-magnify-link-none = Rien
effect-magnify-link-size = Taille
effect-magnify-link-size_and_feather = Taille et contour progressif
effect-magnify-shape = Forme
effect-magnify-shape-circle = Cercle
effect-magnify-shape-square = Carré
effect-magnify-feather = Contour progressif
effect-magnify-opacity = Opacité
effect-magnify-blend = Mode de fusion
effect-magnify-blend-normal = Normal
effect-magnify-blend-darken = Obscurcir
effect-magnify-blend-multiply = Produit
effect-magnify-blend-color_burn = Densité couleur +
effect-magnify-blend-linear_burn = Densité linéaire +
effect-magnify-blend-darker_color = Couleur plus foncée
effect-magnify-blend-add = Ajouter
effect-magnify-blend-lighten = Éclaircir
effect-magnify-blend-screen = Superposition
effect-magnify-blend-color_dodge = Densité couleur -
effect-magnify-blend-lighter_color = Couleur plus claire
effect-magnify-blend-overlay = Incrustation
effect-magnify-blend-soft_light = Lumière tamisée
effect-magnify-blend-hard_light = Lumière crue
effect-magnify-blend-linear_light = Lumière linéaire
effect-magnify-blend-vivid_light = Lumière vive
effect-magnify-blend-pin_light = Lumière ponctuelle
effect-magnify-blend-hard_mix = Mélange maximal
effect-magnify-blend-difference = Différence
effect-magnify-blend-exclusion = Exclusion
effect-magnify-blend-subtract = Soustraction
effect-magnify-blend-divide = Division
effect-magnify-blend-hue = Teinte
effect-magnify-blend-saturation = Saturation
effect-magnify-blend-color = Couleur
effect-magnify-blend-luminosity = Luminosité

effect-polar = Coordonnées polaires
effect-polar-kind = Conversion
effect-polar-kind-to_disc = Calque en disque
effect-polar-kind-to_flat = Disque en calque
effect-polar-amount = Quantité

effect-ripple = Ondes sur l’eau
effect-ripple-center = Centre
effect-ripple-radius = Rayon
effect-ripple-kind = Type
effect-ripple-kind-straight = Droites
effect-ripple-kind-round = Avec tourbillon
effect-ripple-width = Largeur d’onde
effect-ripple-height = Hauteur d’onde
effect-ripple-phase = Phase

# For film from a camera that takes a picture row by row: what moves leans over.
effect-rolling_shutter = Correction d’obturateur déroulant
effect-rolling_shutter-rate = Temps de la première à la dernière ligne
effect-rolling_shutter-scan = La dernière ligne est
effect-rolling_shutter-scan-down = En bas
effect-rolling_shutter-scan-up = En haut
effect-rolling_shutter-scan-right = À droite
effect-rolling_shutter-scan-left = À gauche
effect-rolling_shutter-method = Corriger d’après
effect-rolling_shutter-method-camera = Mouvement de la caméra
effect-rolling_shutter-method-pixels = Mouvement de chaque pixel
effect-rolling_shutter-fill = Remplir les bords

effect-spherize = Sphère
effect-spherize-center = Centre
effect-spherize-radius = Rayon
effect-spherize-amount = Quantité

effect-turbulent_displace = Déplacement turbulent
effect-turbulent_displace-kind = Type
effect-turbulent_displace-kind-turbulent = Turbulent
effect-turbulent_displace-kind-twist = Torsion
effect-turbulent_displace-kind-bulge = Renflement
effect-turbulent_displace-kind-horizontal = Horizontale
effect-turbulent_displace-kind-vertical = Verticale
effect-turbulent_displace-amount = Quantité
effect-turbulent_displace-size = Taille
effect-turbulent_displace-offset = Décalage
effect-turbulent_displace-complexity = Complexité
effect-turbulent_displace-evolution = Évolution
effect-turbulent_displace-seed = Générateur aléatoire
effect-turbulent_displace-pin = Bords immobiles
effect-turbulent_displace-pin-none = Aucun
effect-turbulent_displace-pin-all = Toutes
effect-turbulent_displace-pin-sides = Gauche et droit
effect-turbulent_displace-pin-top_bottom = Haut et bas
effect-turbulent_displace-pin-left = Gauche
effect-turbulent_displace-pin-top = Haut
effect-turbulent_displace-pin-right = Droit
effect-turbulent_displace-pin-bottom = Bas

effect-twirl = Tourbillon
effect-twirl-center = Centre
effect-twirl-radius = Rayon
effect-twirl-angle = Angle

effect-wave = Onde
effect-wave-kind = Type
effect-wave-kind-sine = Sinus
effect-wave-kind-triangle = Triangle
effect-wave-kind-square = Carrée
effect-wave-kind-sawtooth = Dents de scie
effect-wave-kind-circles = Demi-cercles
effect-wave-kind-noise = Aléatoire
effect-wave-height = Hauteur d’onde
effect-wave-width = Largeur d’onde
effect-wave-direction = Direction
effect-wave-phase = Phase
effect-wave-pin = Bords immobiles
effect-wave-pin-none = Aucun
effect-wave-pin-all = Toutes
effect-wave-pin-sides = Gauche et droit
effect-wave-pin-top_bottom = Haut et bas
effect-wave-pin-left = Gauche
effect-wave-pin-top = Haut
effect-wave-pin-right = Droit
effect-wave-pin-bottom = Bas

effect-beam = Rayon lumineux
effect-beam-start = Début
effect-beam-end = Fin
effect-beam-length = Longueur
effect-beam-time = Temps
effect-beam-start_width = Épaisseur au début
effect-beam-end_width = Épaisseur à la fin
effect-beam-softness = Douceur
effect-beam-inside = Couleur intérieure
effect-beam-outside = Couleur du bord
effect-beam-blend = Dessiner
effect-beam-blend-over = Par-dessus le calque
effect-beam-blend-inside = Là où est le calque
effect-beam-blend-alone = Sans le calque
effect-beam-amount = Quantité

effect-cells = Cellules
effect-cells-kind = Type
effect-cells-kind-bubbles = Bulles
effect-cells-kind-borders = Limites
effect-cells-kind-plates = Plaques
effect-cells-size = Taille
effect-cells-offset = Décalage
effect-cells-disorder = Désordre
effect-cells-contrast = Contraste
effect-cells-invert = Inverser
effect-cells-evolution = Évolution
effect-cells-seed = Générateur aléatoire
effect-cells-dark = Couleur sombre
effect-cells-bright = Couleur claire
effect-cells-blend = Dessiner
effect-cells-blend-over = Par-dessus le calque
effect-cells-blend-inside = Là où est le calque
effect-cells-blend-alone = Sans le calque
effect-cells-amount = Quantité

effect-checkerboard = Damier
effect-checkerboard-anchor = Point d’ancrage
effect-checkerboard-width = Largeur de case
effect-checkerboard-height = Hauteur de case
effect-checkerboard-color = Couleur
effect-checkerboard-blend = Dessiner
effect-checkerboard-blend-over = Par-dessus le calque
effect-checkerboard-blend-inside = Là où est le calque
effect-checkerboard-blend-alone = Sans le calque
effect-checkerboard-amount = Quantité

effect-ellipse = Ellipse
effect-ellipse-center = Centre
effect-ellipse-width = Largeur
effect-ellipse-height = Hauteur
effect-ellipse-thickness = Épaisseur de l’anneau
effect-ellipse-feather = Contour progressif
effect-ellipse-invert = Inverser
effect-ellipse-color = Couleur
effect-ellipse-blend = Dessiner
effect-ellipse-blend-over = Par-dessus le calque
effect-ellipse-blend-inside = Là où est le calque
effect-ellipse-blend-alone = Sans le calque
effect-ellipse-amount = Quantité

effect-grid = Grille
effect-grid-anchor = Point d’ancrage
effect-grid-width = Largeur de case
effect-grid-height = Hauteur de case
effect-grid-border = Épaisseur des lignes
effect-grid-color = Couleur
effect-grid-blend = Dessiner
effect-grid-blend-over = Par-dessus le calque
effect-grid-blend-inside = Là où est le calque
effect-grid-blend-alone = Sans le calque
effect-grid-amount = Quantité

effect-lens_flare = Reflet d’objectif
effect-lens_flare-light = Source de lumière
effect-lens_flare-size = Taille
effect-lens_flare-brightness = Luminosité
effect-lens_flare-color = Couleur
effect-lens_flare-rays = Rayons
effect-lens_flare-turn = Rotation des rayons
effect-lens_flare-ghosts = Reflets
effect-lens_flare-blend = Mode
effect-lens_flare-blend-add = Ajouter
effect-lens_flare-blend-screen = Superposition
effect-lens_flare-blend-alone = Sans le calque

effect-lightning = Éclair
effect-lightning-start = Début
effect-lightning-end = Fin
effect-lightning-amplitude = Amplitude
effect-lightning-detail = Détail
effect-lightning-branches = Branches
effect-lightning-width = Épaisseur des lignes
effect-lightning-glow = Rayon de la lueur
effect-lightning-core = Couleur du cœur
effect-lightning-color = Couleur de la lueur
effect-lightning-evolution = Évolution
effect-lightning-seed = Générateur aléatoire
effect-lightning-blend = Dessiner
effect-lightning-blend-over = Par-dessus le calque
effect-lightning-blend-inside = Là où est le calque
effect-lightning-blend-alone = Sans le calque
effect-lightning-amount = Quantité

effect-mask_stroke = Contour de masque
effect-mask_stroke-mask = Masque
effect-mask_stroke-in_turn = Un masque après l’autre
effect-mask_stroke-color = Couleur
effect-mask_stroke-width = Épaisseur
effect-mask_stroke-softness = Douceur
effect-mask_stroke-spacing = Espacement des touches
effect-mask_stroke-start = Début
effect-mask_stroke-end = Fin
effect-mask_stroke-blend = Dessiner
effect-mask_stroke-blend-over = Par-dessus le calque
effect-mask_stroke-blend-inside = Là où est le calque
effect-mask_stroke-blend-alone = Sans le calque
effect-mask_stroke-blend-reveal = Révèle le calque
effect-mask_stroke-amount = Quantité

# Sound as a picture: how strong each pitch is, and the wave.
effect-sound_spectrum = Spectre sonore
effect-sound_spectrum-sound = Son de
effect-sound_spectrum-channel = Canal
effect-sound_spectrum-channel-both = Les deux
effect-sound_spectrum-channel-left = Gauche
effect-sound_spectrum-channel-right = Droit
effect-sound_spectrum-start = Début
effect-sound_spectrum-end = Fin
effect-sound_spectrum-form = Forme
effect-sound_spectrum-form-line = Ligne
effect-sound_spectrum-form-circle = Cercle autour du début
effect-sound_spectrum-form-mask = Le long d’un masque
effect-sound_spectrum-mask = Masque
effect-sound_spectrum-style = Style
effect-sound_spectrum-style-bars = Barres
effect-sound_spectrum-style-line = Ligne
effect-sound_spectrum-style-dots = Points
effect-sound_spectrum-side = Côté
effect-sound_spectrum-side-both = Les deux
effect-sound_spectrum-side-above = Dessus
effect-sound_spectrum-side-below = Dessous
effect-sound_spectrum-bars = Nombre de barres
effect-sound_spectrum-low = Plus basse fréquence, Hz
effect-sound_spectrum-high = Plus haute fréquence, Hz
effect-sound_spectrum-scale = Répartir les fréquences
effect-sound_spectrum-scale-octaves = Par octaves
effect-sound_spectrum-scale-hertz = Régulièrement en hertz
effect-sound_spectrum-range = Niveau le plus faible, dB sous le maximum
effect-sound_spectrum-window = Moyenne sur, ms
effect-sound_spectrum-height = Hauteur
effect-sound_spectrum-thickness = Épaisseur
effect-sound_spectrum-softness = Douceur
effect-sound_spectrum-color = Couleur
effect-sound_spectrum-blend = Dessiner
effect-sound_spectrum-blend-over = Par-dessus le calque
effect-sound_spectrum-blend-inside = Là où est le calque
effect-sound_spectrum-blend-alone = Sans le calque
effect-sound_spectrum-amount = Quantité
effect-sound_spectrum-color_end = Couleur à pleine hauteur

effect-sound_wave = Onde sonore
effect-sound_wave-sound = Son de
effect-sound_wave-channel = Canal
effect-sound_wave-channel-both = Les deux
effect-sound_wave-channel-left = Gauche
effect-sound_wave-channel-right = Droit
effect-sound_wave-start = Début
effect-sound_wave-end = Fin
effect-sound_wave-form = Forme
effect-sound_wave-form-line = Ligne
effect-sound_wave-form-circle = Cercle autour du début
effect-sound_wave-form-mask = Le long d’un masque
effect-sound_wave-mask = Masque
effect-sound_wave-style = Style
effect-sound_wave-style-bars = Barres
effect-sound_wave-style-line = Ligne
effect-sound_wave-style-dots = Points
effect-sound_wave-points = Nombre de points
effect-sound_wave-window = Durée affichée, ms
effect-sound_wave-height = Hauteur
effect-sound_wave-thickness = Épaisseur
effect-sound_wave-softness = Douceur
effect-sound_wave-color = Couleur
effect-sound_wave-blend = Dessiner
effect-sound_wave-blend-over = Par-dessus le calque
effect-sound_wave-blend-inside = Là où est le calque
effect-sound_wave-blend-alone = Sans le calque
effect-sound_wave-amount = Quantité

effect-color_key = Incrustation par couleur
effect-color_key-color = Couleur
effect-color_key-tolerance = Tolérance
effect-color_key-softness = Douceur
effect-color_key-invert = Cette couleur seule
effect-color_key-shift = Décaler le bord
effect-color_key-edge_softness = Douceur du bord
effect-color_key-sides = Laisser les côtés
effect-color_key-view = Afficher
effect-color_key-view-result = Résultat
effect-color_key-view-matte = Ce qui reste

effect-cryptomatte = Cache depuis des objets
effect-cryptomatte-layer = Calque avec objets (Aucun : celui-ci)
effect-cryptomatte-group = Groupe
effect-cryptomatte-objects = Objets
effect-cryptomatte-invert = Inverser
effect-cryptomatte-view = Afficher
effect-cryptomatte-view-result = Résultat
effect-cryptomatte-view-matte = Ce qui reste
effect-cryptomatte-view-colours = Tous les objets en couleurs

effect-difference_key = Incrustation par différence
effect-difference_key-map = Comparer avec
effect-difference_key-place = Place du calque
effect-difference_key-place-stretched = Étiré sur le calque
effect-difference_key-place-in_place = À sa place
effect-difference_key-tolerance = Tolérance
effect-difference_key-softness = Douceur
effect-difference_key-invert = Garder l’identique
effect-difference_key-shift = Décaler le bord
effect-difference_key-edge_softness = Douceur du bord
effect-difference_key-sides = Laisser les côtés
effect-difference_key-view = Afficher
effect-difference_key-view-result = Résultat
effect-difference_key-view-matte = Ce qui reste

effect-luma_key = Incrustation par luminosité
effect-luma_key-channel = Selon
effect-luma_key-channel-lightness = Luminosité
effect-luma_key-channel-red = Rouge
effect-luma_key-channel-green = Vert
effect-luma_key-channel-blue = Bleu
effect-luma_key-low = Garder dès
effect-luma_key-low_softness = Doux en bas
effect-luma_key-high = Garder jusqu’à
effect-luma_key-high_softness = Doux en haut
effect-luma_key-invert = Inverser
effect-luma_key-shift = Décaler le bord
effect-luma_key-edge_softness = Douceur du bord
effect-luma_key-sides = Laisser les côtés
effect-luma_key-view = Afficher
effect-luma_key-view-result = Résultat
effect-luma_key-view-matte = Ce qui reste

effect-range_key = Incrustation par gamme
effect-range_key-hue = Teinte
effect-range_key-hue_width = Étendue
effect-range_key-saturation_low = Satur. dès
effect-range_key-saturation_high = Satur. jusqu’à
effect-range_key-brightness_low = Lumin. dès
effect-range_key-brightness_high = Lumin. jusqu’à
effect-range_key-softness = Douceur
effect-range_key-invert = Cette gamme seule
effect-range_key-shift = Décaler le bord
effect-range_key-edge_softness = Douceur du bord
effect-range_key-sides = Laisser les côtés
effect-range_key-view = Afficher
effect-range_key-view-result = Résultat
effect-range_key-view-matte = Ce qui reste

effect-screen_key = Incrustation sur fond vert
effect-screen_key-color = Couleur fond
effect-screen_key-protect = Protéger le reste
effect-screen_key-gain = Force
effect-screen_key-edge = Largeur bord
effect-screen_key-clip_black = Transparent jusqu’à
effect-screen_key-clip_white = Opaque dès
effect-screen_key-shift = Décaler le bord
effect-screen_key-edge_softness = Douceur du bord
effect-screen_key-sides = Laisser les côtés
effect-screen_key-view = Afficher
effect-screen_key-view-result = Résultat
effect-screen_key-view-matte = Ce qui reste

effect-spill = Retirer le reflet du fond
effect-spill-color = Couleur fond
effect-spill-amount = Quantité
effect-spill-protect = Protéger le reste
effect-spill-keep_light = Préserver la luminosité
effect-spill-tint = Couleur de la lumière

effect-fractal_noise = Bruit fractal
effect-fractal_noise-kind = Type
effect-fractal_noise-kind-basic = Simple
effect-fractal_noise-kind-turbulent = Turbulent
effect-fractal_noise-kind-ridged = Crêtes
effect-fractal_noise-invert = Inverser
effect-fractal_noise-contrast = Contraste
effect-fractal_noise-brightness = Luminosité
effect-fractal_noise-size = Taille
effect-fractal_noise-stretch = Étirement
effect-fractal_noise-rotation = Rotation
effect-fractal_noise-offset = Décalage
effect-fractal_noise-complexity = Complexité
effect-fractal_noise-influence = Force du détail
effect-fractal_noise-detail = Taille du détail
effect-fractal_noise-evolution = Évolution
effect-fractal_noise-cycle = Boucle en tours
effect-fractal_noise-seed = Générateur aléatoire
effect-fractal_noise-amount = Quantité

effect-dust_and_scratches = Poussières et rayures
effect-dust_and_scratches-radius = Rayon
effect-dust_and_scratches-threshold = Seuil

effect-grain = Ajouter du grain
effect-grain-amount = Quantité
effect-grain-size = Taille
effect-grain-color = Couleur
effect-grain-shadows = Tons foncés
effect-grain-midtones = Tons moyens
effect-grain-highlights = Tons clairs
effect-grain-moves = Nouveau à chaque image
effect-grain-seed = Générateur aléatoire

effect-match_grain = Assortir le grain
effect-match_grain-like = Grain comme
effect-match_grain-place = Position
effect-match_grain-place-stretched = Étiré sur le calque
effect-match_grain-place-in_place = Comme dans la composition
effect-match_grain-amount = Quantité
effect-match_grain-color = Couleur
effect-match_grain-moves = Nouveau à chaque image
effect-match_grain-seed = Générateur aléatoire

effect-median = Médiane
effect-median-radius = Rayon
effect-median-alpha = Alpha aussi

effect-noise = Bruit
effect-noise-amount = Quantité
effect-noise-kind = Type
effect-noise-kind-even = Uniforme
effect-noise-kind-bell = Gaussien
effect-noise-color = En couleur
effect-noise-moves = Nouveau à chaque image
effect-noise-seed = Générateur aléatoire

effect-remove_grain = Retirer le grain
effect-remove_grain-amount = De luminosité
effect-remove_grain-color = De couleur
effect-remove_grain-frames = Utiliser les images voisines
effect-remove_grain-view = Afficher
effect-remove_grain-view-result = Résultat
effect-remove_grain-view-grain = Ce qui est retiré

effects-no-layer = Aucun
effects-no-objects = Aucun objet dans le fichier
effects-this-layer = Ce calque
effects-all-masks = Tous les masques
effects-no-mask = Aucun masque
effects-no-masks = Pas encore de masque
effects-mask-gone = Masque supprimé
effects-is-on = Activé
effects-off = Désactivé
effects-names-hint = Un par ligne

effect-angle_control = Contrôle d’angle
effect-angle_control-angle = Angle

effect-checkbox_control = Contrôle de case
effect-checkbox_control-checkbox = Case à cocher

effect-color_control = Contrôle de couleur
effect-color_control-color = Couleur

effect-dropdown_menu_control = Contrôle de menu
effect-dropdown_menu_control-menu = Menu
effect-dropdown_menu_control-items = Éléments

effect-layer_control = Contrôle de calque
effect-layer_control-layer = Calque

effect-point_control = Contrôle de point
effect-point_control-point = Point

effect-slider_control = Contrôle de curseur
effect-slider_control-slider = Curseur

effect-channels = Permuter les couches
effect-channels-red = Rouge depuis
effect-channels-red-red = Rouge
effect-channels-red-green = Vert
effect-channels-red-blue = Bleu
effect-channels-red-alpha = Opacité
effect-channels-red-lightness = Luminosité
effect-channels-red-other_red = Rouge de l’autre
effect-channels-red-other_green = Vert de l’autre
effect-channels-red-other_blue = Bleu de l’autre
effect-channels-red-other_alpha = Opacité de l’autre
effect-channels-red-other_lightness = Luminosité de l’autre
effect-channels-red-full = Plein
effect-channels-red-none = Vide
effect-channels-green = Vert depuis
effect-channels-green-red = Rouge
effect-channels-green-green = Vert
effect-channels-green-blue = Bleu
effect-channels-green-alpha = Opacité
effect-channels-green-lightness = Luminosité
effect-channels-green-other_red = Rouge de l’autre
effect-channels-green-other_green = Vert de l’autre
effect-channels-green-other_blue = Bleu de l’autre
effect-channels-green-other_alpha = Opacité de l’autre
effect-channels-green-other_lightness = Luminosité de l’autre
effect-channels-green-full = Plein
effect-channels-green-none = Vide
effect-channels-blue = Bleu depuis
effect-channels-blue-red = Rouge
effect-channels-blue-green = Vert
effect-channels-blue-blue = Bleu
effect-channels-blue-alpha = Opacité
effect-channels-blue-lightness = Luminosité
effect-channels-blue-other_red = Rouge de l’autre
effect-channels-blue-other_green = Vert de l’autre
effect-channels-blue-other_blue = Bleu de l’autre
effect-channels-blue-other_alpha = Opacité de l’autre
effect-channels-blue-other_lightness = Luminosité de l’autre
effect-channels-blue-full = Plein
effect-channels-blue-none = Vide
effect-channels-alpha = Opacité depuis
effect-channels-alpha-red = Rouge
effect-channels-alpha-green = Vert
effect-channels-alpha-blue = Bleu
effect-channels-alpha-alpha = Opacité
effect-channels-alpha-lightness = Luminosité
effect-channels-alpha-other_red = Rouge de l’autre
effect-channels-alpha-other_green = Vert de l’autre
effect-channels-alpha-other_blue = Bleu de l’autre
effect-channels-alpha-other_alpha = Opacité de l’autre
effect-channels-alpha-other_lightness = Luminosité de l’autre
effect-channels-alpha-full = Plein
effect-channels-alpha-none = Vide
effect-channels-map = Autre calque
effect-channels-place = Place du calque
effect-channels-place-stretched = Étiré sur le calque
effect-channels-place-in_place = À sa place

effect-channel_space = Couches en teinte ou luminosité
effect-channel_space-space = Les couches deviennent
effect-channel_space-space-hsl = Teinte, saturation, luminosité
effect-channel_space-space-hsv = Teinte, saturation, valeur
effect-channel_space-space-yuv = YUV
effect-channel_space-back = Revenir au rouge, vert, bleu

effect-invert = Inverser
effect-invert-channel = Couche
effect-invert-channel-rgb = Toutes les couleurs
effect-invert-channel-red = Rouge
effect-invert-channel-green = Vert
effect-invert-channel-blue = Bleu
effect-invert-channel-alpha = Opacité
effect-invert-channel-lightness = Clarté
effect-invert-amount = Quantité

effect-layer_matte = Cache depuis un calque
effect-layer_matte-map = Calque (Aucun : celui-ci)
effect-layer_matte-place = Place du calque
effect-layer_matte-place-stretched = Étiré sur le calque
effect-layer_matte-place-in_place = À sa place
effect-layer_matte-channel = Cache selon
effect-layer_matte-channel-alpha = Opacité
effect-layer_matte-channel-lightness = Luminosité
effect-layer_matte-channel-red = Rouge
effect-layer_matte-channel-green = Vert
effect-layer_matte-channel-blue = Bleu
effect-layer_matte-invert = À l’envers
effect-layer_matte-keep_own = Garder l’alpha

effect-unmult = Retirer le noir
effect-unmult-black = Noir jusqu’à

effect-matte_clean = Nettoyer le cache
effect-matte_clean-clip_black = Transparent jusqu’à
effect-matte_clean-clip_white = Opaque dès
effect-matte_clean-specks = Points jusqu’à
effect-matte_clean-holes = Trous jusqu’à
effect-matte_clean-view = Afficher
effect-matte_clean-view-result = Résultat
effect-matte_clean-view-matte = Cache

effect-matte_edge = Bord du cache
effect-matte_edge-shift = Décaler le bord
effect-matte_edge-softness = Douceur
effect-matte_edge-second_shift = Puis décaler encore
effect-matte_edge-sides = Laisser les côtés
effect-matte_edge-view = Afficher
effect-matte_edge-view-result = Résultat
effect-matte_edge-view-matte = Cache

effect-matte_steady = Stabiliser le cache
effect-matte_steady-frames = Images de chaque côté
effect-matte_steady-amount = Quantité
effect-matte_steady-limit = Tremblement maximal
effect-matte_steady-view = Afficher
effect-matte_steady-view-result = Résultat
effect-matte_steady-view-matte = Cache

# Echoes come after the layer, or before it if the seconds are negative.
effect-echo = Écho
effect-echo-delay = Intervalle (s)
effect-echo-count = Nombre
effect-echo-strength = Force initiale
effect-echo-fade = Perte par écho
effect-echo-mode = Placement
effect-echo-mode-behind = Derrière le calque
effect-echo-mode-in_front = Devant le calque
effect-echo-mode-add = Ajouter
effect-echo-mode-screen = Superposition
effect-echo-mode-lighter = Le plus clair
effect-echo-mode-darker = Le plus sombre
effect-echo-mode-average = Moyenne

# Choppy movement: fewer pictures a second than the composition has.
# For film that was shot with a short exposure, or drawn.
effect-motion_trail = Flou de mouvement d’après l’image
effect-motion_trail-shutter = Angle d’obturateur

effect-posterize_time = Mouvement saccadé
effect-posterize_time-rate = Images/s

effect-time_displacement = Déplacement dans le temps
effect-time_displacement-map = Carte (Aucun : ce calque)
effect-time_displacement-place = Place de la carte
effect-time_displacement-place-stretched = Étirée sur le calque
effect-time_displacement-place-in_place = À sa place
effect-time_displacement-time = Secondes N/B
effect-time_displacement-steps = Moments/s
effect-time_displacement-mix = Fondre moments
