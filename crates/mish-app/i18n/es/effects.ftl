# SPDX-License-Identifier: GPL-3.0-only
# Effects: effect-<effect> is its name, effect-<effect>-<parameter> that of a parameter, and
# with -<item> after it that of a choice in a menu.

effects-category-blur = Desenfocar y enfocar
effects-category-channel = Canales
effects-category-color = Color
effects-category-control = Controles para expresiones
effects-category-distort = Distorsionar
effects-category-generate = Generar
effects-category-key = Incrustación
effects-category-noise = Ruido y grano
effects-category-stylize = Estilizar
effects-category-time = Tiempo
effects-category-transition = Transiciones

effects-search = Buscar efectos y ajustes
effects-presets = Mis ajustes
effects-apply = Aplicar a las capas seleccionadas
effects-add = Añadir un efecto
effects-on = El efecto está activado
pick-color = Tomar un color de la imagen
pick-objects = Elegir objetos en la imagen
effects-reset = Restablecer
effects-pick-layer = Seleccione una capa con imagen
effects-none = No hay efectos
effects-none-hint = Arrastre uno aquí o añádalo con el signo más
effects-no-picture = Esta capa no tiene imagen que cambiar, pero puede tener controles para expresiones
effects-only-sound = Esta capa solo se oye. Para verla, añada «Espectro de sonido» u «Onda de sonido» desde Generar, o controles para expresiones
effects-locked = La capa está bloqueada
effects-unknown = Esta versión del programa no tiene este efecto. En el proyecto se queda como está
effects-preset-title = Guardar ajuste
effects-preset-replaces = Reemplaza el ajuste con este nombre
effects-preset-saved = Ajuste guardado: { $name }
effects-preset-failed = No se pudo cambiar el ajuste: { $why }
effects-delete-preset = Eliminar ajuste
effects-delete-for-good = Eliminar para siempre
effects-broken-presets = { $n ->
    [one] No se puede leer { $n } archivo de ajustes
   *[other] No se pueden leer { $n } archivos de ajustes
}

curve-add = Añadir un punto
curve-point = Punto { $n }
curve-input = Entrada
curve-output = Salida
curve-delete = Eliminar punto
curve-straight = Enderezar

table-choose = Elegir un archivo…
table-missing = No se encontró { $file }, el efecto no cambia nada
table-unreadable = No se puede leer { $file } como LUT, el efecto no cambia nada

effect-box_blur = Desenfoque de cuadro
effect-box_blur-radius = Radio
effect-box_blur-iterations = Repeticiones
effect-box_blur-directions = Direcciones
effect-box_blur-directions-both = Ambas
effect-box_blur-directions-across = Horizontal
effect-box_blur-directions-down = Vertical
effect-box_blur-keep_shape = Mantener borde

effect-channel_blur = Desenfoque por canales
effect-channel_blur-red = Radio del rojo
effect-channel_blur-green = Radio del verde
effect-channel_blur-blue = Radio del azul
effect-channel_blur-alpha = Radio de la opacidad
effect-channel_blur-directions = Direcciones
effect-channel_blur-directions-both = Ambas
effect-channel_blur-directions-across = Horizontal
effect-channel_blur-directions-down = Vertical

effect-directional_blur = Desenfoque direccional
effect-directional_blur-direction = Dirección
effect-directional_blur-length = Longitud

effect-gaussian_blur = Desenfoque gaussiano
effect-gaussian_blur-radius = Radio
effect-gaussian_blur-directions = Direcciones
effect-gaussian_blur-directions-both = Ambas
effect-gaussian_blur-directions-across = Horizontal
effect-gaussian_blur-directions-down = Vertical
effect-gaussian_blur-keep_shape = Mantener borde

effect-lens_blur = Desenfoque de lente
effect-lens_blur-radius = Radio
effect-lens_blur-shape = Forma del iris
effect-lens_blur-shape-circle = Círculo
effect-lens_blur-shape-three = 3 hojas
effect-lens_blur-shape-four = 4 hojas
effect-lens_blur-shape-five = 5 hojas
effect-lens_blur-shape-six = 6 hojas
effect-lens_blur-shape-seven = 7 hojas
effect-lens_blur-shape-eight = 8 hojas
effect-lens_blur-rotation = Rotación
effect-lens_blur-roundness = Redondez
effect-lens_blur-highlights = Ganancia luces
effect-lens_blur-threshold = Umbral de luces
effect-lens_blur-map = Mapa de profundidad
effect-lens_blur-place = Lugar del mapa
effect-lens_blur-place-stretched = Estirado sobre la capa
effect-lens_blur-place-in_place = En su sitio
effect-lens_blur-focus = Profundidad enfocada

effect-map_blur = Desenfoque por mapa
effect-map_blur-radius = Radio
effect-map_blur-map = Capa de mapa
effect-map_blur-place = Lugar del mapa
effect-map_blur-place-stretched = Estirado sobre la capa
effect-map_blur-place-in_place = En su sitio
effect-map_blur-invert = Desenfocar lo oscuro

effect-sharpen = Enfocar
effect-sharpen-amount = Cantidad
effect-sharpen-radius = Radio
effect-sharpen-threshold = Umbral

effect-spin_blur = Desenfoque giratorio
effect-spin_blur-center = Centro
effect-spin_blur-angle = Ángulo

effect-surface_blur = Desenfoque que conserva bordes
effect-surface_blur-radius = Radio
effect-surface_blur-threshold = Umbral
effect-surface_blur-view = Vista
effect-surface_blur-view-picture = Imagen
effect-surface_blur-view-edges = Bordes
effect-surface_blur-view-both = Bordes sobre la imagen

effect-zoom_blur = Desenfoque de zoom
effect-zoom_blur-center = Centro
effect-zoom_blur-amount = Cantidad

effect-color_balance = Equilibrio de color
effect-color_balance-shadow_red = Sombras: Rojo
effect-color_balance-shadow_green = Sombras: Verde
effect-color_balance-shadow_blue = Sombras: Azul
effect-color_balance-middle_red = Medios: Rojo
effect-color_balance-middle_green = Medios: Verde
effect-color_balance-middle_blue = Medios: Azul
effect-color_balance-light_red = Luces: Rojo
effect-color_balance-light_green = Luces: Verde
effect-color_balance-light_blue = Luces: Azul
effect-color_balance-keep_light = Conservar luminosidad

effect-curves = Curvas
effect-curves-all = Todos los colores
effect-curves-red = Rojo
effect-curves-green = Verde
effect-curves-blue = Azul
effect-curves-alpha = Alfa

effect-exposure = Exposición
effect-exposure-stops = Pasos
effect-exposure-offset = Desplazamiento
effect-exposure-gamma = Gamma

effect-hue_saturation = Tono/Saturación
effect-hue_saturation-range = Colores
effect-hue_saturation-range-all = Todos
effect-hue_saturation-range-reds = Rojos
effect-hue_saturation-range-yellows = Amarillos
effect-hue_saturation-range-greens = Verdes
effect-hue_saturation-range-cyans = Cianes
effect-hue_saturation-range-blues = Azules
effect-hue_saturation-range-magentas = Magentas
effect-hue_saturation-hue = Tono
effect-hue_saturation-saturation = Saturación
effect-hue_saturation-lightness = Claridad
effect-hue_saturation-colorize = Colorear

effect-levels = Niveles
effect-levels-channel = Canal
effect-levels-channel-all = Todos los colores
effect-levels-channel-red = Rojo
effect-levels-channel-green = Verde
effect-levels-channel-blue = Azul
effect-levels-channel-alpha = Alfa
effect-levels-black = Negro de entrada
effect-levels-white = Blanco de entrada
effect-levels-gamma = Gamma
effect-levels-out_black = Negro de salida
effect-levels-out_white = Blanco de salida
effect-levels-clip_black = Recortar negros
effect-levels-clip_white = Recortar blancos

effect-lut = Aplicar LUT
effect-lut-file = Archivo
effect-lut-amount = Cantidad

effect-photo_filter = Filtro de fotografía
effect-photo_filter-color = Color
effect-photo_filter-density = Densidad
effect-photo_filter-keep_light = Conservar luminosidad

effect-tint = Tinte
effect-tint-black = El negro pasa a
effect-tint-white = El blanco pasa a
effect-tint-amount = Cantidad

effect-tritone = Tritono
effect-tritone-shadows = Sombras
effect-tritone-middle = Medios tonos
effect-tritone-highlights = Luces
effect-tritone-amount = Cantidad

effect-fill = Relleno
effect-fill-color = Color
effect-fill-amount = Cantidad

effect-four_colors = Degradado de 4 colores
effect-four_colors-point_1 = Punto 1
effect-four_colors-color_1 = Color 1
effect-four_colors-point_2 = Punto 2
effect-four_colors-color_2 = Color 2
effect-four_colors-point_3 = Punto 3
effect-four_colors-color_3 = Color 3
effect-four_colors-point_4 = Punto 4
effect-four_colors-color_4 = Color 4
effect-four_colors-softness = Suavidad
effect-four_colors-scatter = Dispersión
effect-four_colors-amount = Cantidad

effect-gradient = Degradado
effect-gradient-start = Inicio
effect-gradient-start_color = Color inicial
effect-gradient-end = Fin
effect-gradient-end_color = Color final
effect-gradient-shape = Forma
effect-gradient-shape-linear = Degradado lineal
effect-gradient-shape-radial = Degradado radial
effect-gradient-scatter = Dispersión
effect-gradient-amount = Cantidad

effect-drop_shadow = Sombra paralela
effect-drop_shadow-color = Color
effect-drop_shadow-opacity = Opacidad
effect-drop_shadow-direction = Dirección
effect-drop_shadow-distance = Distancia
effect-drop_shadow-softness = Suavidad
effect-drop_shadow-only = Solo la sombra

effect-glow = Resplandor
effect-glow-threshold = Umbral
effect-glow-radius = Radio
effect-glow-intensity = Intensidad
effect-glow-colors = Colores
effect-glow-colors-own = De la capa
effect-glow-colors-chosen = Elegido
effect-glow-color = Color
effect-glow-mode = Modo
effect-glow-mode-add = Sumar
effect-glow-mode-screen = Trama
effect-glow-only = Solo el resplandor

effect-mirror = Espejo
effect-mirror-center = Centro
effect-mirror-angle = Ángulo

effect-offset = Desplazamiento
effect-offset-center = Centro nuevo
effect-offset-original = Mezcla original

effect-gradient_wipe = Barrido de degradado
effect-gradient_wipe-completion = Progreso
effect-gradient_wipe-softness = Suavidad
effect-gradient_wipe-invert = Claros primero
effect-gradient_wipe-map = Capa de mapa
effect-gradient_wipe-place = Lugar del mapa
effect-gradient_wipe-place-stretched = Estirado sobre la capa
effect-gradient_wipe-place-in_place = En su sitio

effect-linear_wipe = Barrido lineal
effect-linear_wipe-completion = Progreso
effect-linear_wipe-angle = Dirección
effect-linear_wipe-feather = Calado

effect-radial_wipe = Barrido radial
effect-radial_wipe-completion = Progreso
effect-radial_wipe-start = Ángulo inicial
effect-radial_wipe-center = Centro
effect-radial_wipe-way = Sentido
effect-radial_wipe-way-clockwise = Sentido horario
effect-radial_wipe-way-counterclockwise = Sentido antihorario
effect-radial_wipe-way-both = Ambos sentidos
effect-radial_wipe-feather = Calado

effect-motion_tile = Teselado
effect-motion_tile-center = Centro tesela
effect-motion_tile-tile_width = Anchura tesela
effect-motion_tile-tile_height = Altura tesela
effect-motion_tile-output_width = Anchura salida
effect-motion_tile-output_height = Altura salida
effect-motion_tile-mirror = Reflejar bordes
effect-motion_tile-phase = Fase
effect-motion_tile-rows = Desplazar filas

effect-transform = Transformar
effect-transform-anchor = Punto de anclaje
effect-transform-position = Posición
effect-transform-uniform = Proporcional
effect-transform-scale = Escala
effect-transform-scale_width = Escala anchura
effect-transform-skew = Sesgo
effect-transform-skew_axis = Eje de sesgo
effect-transform-rotation = Rotación
effect-transform-opacity = Opacidad

effect-bend = Curvar
effect-bend-kind = Forma
effect-bend-kind-arc = Arco
effect-bend-kind-arc_lower = Borde inferior
effect-bend-kind-arc_upper = Borde superior
effect-bend-kind-arch = Bóveda
effect-bend-kind-bulge = Barril
effect-bend-kind-flag = Bandera
effect-bend-kind-wave = Onda interior
effect-bend-kind-fish = Pez
effect-bend-kind-rise = Subida
effect-bend-kind-inflate = Inflar
effect-bend-kind-squeeze = Apretar
effect-bend-kind-shell_lower = Concha, borde inferior
effect-bend-kind-shell_upper = Concha, borde superior
effect-bend-axis = A lo largo de
effect-bend-axis-across = El ancho
effect-bend-axis-down = El alto
effect-bend-bend = Curvatura
effect-bend-horizontal = Inclinar de lado
effect-bend-vertical = Inclinar atrás

effect-bulge = Abultar
effect-bulge-center = Centro
effect-bulge-horizontal = Radio horizontal
effect-bulge-vertical = Radio vertical
effect-bulge-amount = Cantidad

effect-corner_pin = Fijar esquinas
effect-corner_pin-upper_left = Superior izquierda
effect-corner_pin-upper_right = Superior derecha
effect-corner_pin-lower_left = Inferior izquierda
effect-corner_pin-lower_right = Inferior derecha

effect-displacement_map = Mapa de desplazamiento
effect-displacement_map-map = Capa de mapa
effect-displacement_map-place = Lugar del mapa
effect-displacement_map-place-stretched = Estirado sobre la capa
effect-displacement_map-place-in_place = En su sitio
effect-displacement_map-horizontal_by = Horizontal según
effect-displacement_map-horizontal_by-red = Rojo
effect-displacement_map-horizontal_by-green = Verde
effect-displacement_map-horizontal_by-blue = Azul
effect-displacement_map-horizontal_by-alpha = Alfa
effect-displacement_map-horizontal_by-luminance = Luminancia
effect-displacement_map-horizontal_by-lightness = Claridad
effect-displacement_map-horizontal_by-saturation = Saturación
effect-displacement_map-horizontal_by-hue = Tono
effect-displacement_map-horizontal_by-off = Desactivado
effect-displacement_map-horizontal = Horizontal, máximo
effect-displacement_map-vertical_by = Vertical según
effect-displacement_map-vertical_by-red = Rojo
effect-displacement_map-vertical_by-green = Verde
effect-displacement_map-vertical_by-blue = Azul
effect-displacement_map-vertical_by-alpha = Alfa
effect-displacement_map-vertical_by-luminance = Luminancia
effect-displacement_map-vertical_by-lightness = Claridad
effect-displacement_map-vertical_by-saturation = Saturación
effect-displacement_map-vertical_by-hue = Tono
effect-displacement_map-vertical_by-off = Desactivado
effect-displacement_map-vertical = Vertical, máximo
effect-displacement_map-wrap = Continuar por el borde contrario

effect-lens_distortion = Distorsión de lente
effect-lens_distortion-field_of_view = Campo de visión
effect-lens_distortion-reverse = Enderezar
effect-lens_distortion-along = Medido a lo largo de
effect-lens_distortion-along-width = Ancho
effect-lens_distortion-along-height = Alto
effect-lens_distortion-along-diagonal = Diagonal
effect-lens_distortion-center = Centro

effect-enlarge = Ampliar con detalles
effect-enlarge-center = Centro
effect-enlarge-scale = Escala
effect-enlarge-detail = Detalle
effect-enlarge-noise = Quitar ruido

effect-reshape = Cambiar contorno
effect-reshape-first = Primer contorno
effect-reshape-second = Segundo contorno
effect-reshape-limit = Límite
effect-reshape-amount = Cantidad
effect-reshape-shift = Desplazar por el contorno

effect-smear = Arrastrar
effect-smear-part = Parte
effect-smear-way = Trazado
effect-smear-amount = Cantidad
effect-smear-reach = Alcance
effect-smear-turn = Giro
effect-smear-size = Tamaño al final

effect-magnify = Lupa
effect-magnify-center = Centro
effect-magnify-magnification = Aumento
effect-magnify-size = Tamaño
effect-magnify-link = Crece con el aumento
effect-magnify-link-none = Nada
effect-magnify-link-size = Tamaño
effect-magnify-link-size_and_feather = Tamaño y calado
effect-magnify-shape = Forma
effect-magnify-shape-circle = Círculo
effect-magnify-shape-square = Cuadrado
effect-magnify-feather = Calado
effect-magnify-opacity = Opacidad
effect-magnify-blend = Modo de fusión
effect-magnify-blend-normal = Normal
effect-magnify-blend-darken = Oscurecer
effect-magnify-blend-multiply = Multiplicar
effect-magnify-blend-color_burn = Subexponer color
effect-magnify-blend-linear_burn = Subexposición lineal
effect-magnify-blend-darker_color = Color más oscuro
effect-magnify-blend-add = Sumar
effect-magnify-blend-lighten = Aclarar
effect-magnify-blend-screen = Trama
effect-magnify-blend-color_dodge = Sobreexponer color
effect-magnify-blend-lighter_color = Color más claro
effect-magnify-blend-overlay = Superponer
effect-magnify-blend-soft_light = Luz suave
effect-magnify-blend-hard_light = Luz fuerte
effect-magnify-blend-linear_light = Luz lineal
effect-magnify-blend-vivid_light = Luz intensa
effect-magnify-blend-pin_light = Luz focal
effect-magnify-blend-hard_mix = Mezcla definida
effect-magnify-blend-difference = Diferencia
effect-magnify-blend-exclusion = Exclusión
effect-magnify-blend-subtract = Restar
effect-magnify-blend-divide = Dividir
effect-magnify-blend-hue = Tono
effect-magnify-blend-saturation = Saturación
effect-magnify-blend-color = Color
effect-magnify-blend-luminosity = Luminosidad

effect-polar = Coordenadas polares
effect-polar-kind = Conversión
effect-polar-kind-to_disc = Capa a disco
effect-polar-kind-to_flat = Disco a capa
effect-polar-amount = Cantidad

effect-ripple = Ondas en el agua
effect-ripple-center = Centro
effect-ripple-radius = Radio
effect-ripple-kind = Tipo
effect-ripple-kind-straight = Rectas
effect-ripple-kind-round = Con remolino
effect-ripple-width = Ancho de onda
effect-ripple-height = Alto de onda
effect-ripple-phase = Fase

# For film from a camera that takes a picture row by row: what moves leans over.
effect-rolling_shutter = Corregir obturador rodante
effect-rolling_shutter-rate = Tiempo de la primera fila a la última
effect-rolling_shutter-scan = La última fila está
effect-rolling_shutter-scan-down = Abajo
effect-rolling_shutter-scan-up = Arriba
effect-rolling_shutter-scan-right = A la derecha
effect-rolling_shutter-scan-left = A la izquierda
effect-rolling_shutter-method = Corregir según
effect-rolling_shutter-method-camera = Movimiento de la cámara
effect-rolling_shutter-method-pixels = Movimiento de cada píxel
effect-rolling_shutter-fill = Rellenar los bordes

effect-spherize = Esfera
effect-spherize-center = Centro
effect-spherize-radius = Radio
effect-spherize-amount = Cantidad

effect-turbulent_displace = Desplazamiento turbulento
effect-turbulent_displace-kind = Tipo
effect-turbulent_displace-kind-turbulent = Turbulento
effect-turbulent_displace-kind-twist = Torsión
effect-turbulent_displace-kind-bulge = Abultar
effect-turbulent_displace-kind-horizontal = Horizontal
effect-turbulent_displace-kind-vertical = Vertical
effect-turbulent_displace-amount = Cantidad
effect-turbulent_displace-size = Tamaño
effect-turbulent_displace-offset = Desplazamiento
effect-turbulent_displace-complexity = Complejidad
effect-turbulent_displace-evolution = Evolución
effect-turbulent_displace-seed = Semilla aleatoria
effect-turbulent_displace-pin = Bordes que no se mueven
effect-turbulent_displace-pin-none = Ninguna
effect-turbulent_displace-pin-all = Todos
effect-turbulent_displace-pin-sides = Izquierdo y derecho
effect-turbulent_displace-pin-top_bottom = Superior e inferior
effect-turbulent_displace-pin-left = Izquierdo
effect-turbulent_displace-pin-top = Superior
effect-turbulent_displace-pin-right = Derecho
effect-turbulent_displace-pin-bottom = Inferior

effect-twirl = Remolino
effect-twirl-center = Centro
effect-twirl-radius = Radio
effect-twirl-angle = Ángulo

effect-wave = Onda
effect-wave-kind = Tipo
effect-wave-kind-sine = Seno
effect-wave-kind-triangle = Triángulo
effect-wave-kind-square = Cuadrada
effect-wave-kind-sawtooth = Diente de sierra
effect-wave-kind-circles = Semicírculos
effect-wave-kind-noise = Aleatoria
effect-wave-height = Alto de onda
effect-wave-width = Ancho de onda
effect-wave-direction = Dirección
effect-wave-phase = Fase
effect-wave-pin = Bordes que no se mueven
effect-wave-pin-none = Ninguna
effect-wave-pin-all = Todos
effect-wave-pin-sides = Izquierdo y derecho
effect-wave-pin-top_bottom = Superior e inferior
effect-wave-pin-left = Izquierdo
effect-wave-pin-top = Superior
effect-wave-pin-right = Derecho
effect-wave-pin-bottom = Inferior

effect-beam = Rayo
effect-beam-start = Inicio
effect-beam-end = Fin
effect-beam-length = Longitud
effect-beam-time = Tiempo
effect-beam-start_width = Grosor al inicio
effect-beam-end_width = Grosor al final
effect-beam-softness = Suavidad
effect-beam-inside = Color interior
effect-beam-outside = Color del borde
effect-beam-blend = Dibujar
effect-beam-blend-over = Sobre la capa
effect-beam-blend-inside = Solo donde está la capa
effect-beam-blend-alone = Sin la capa
effect-beam-amount = Cantidad

effect-cells = Células
effect-cells-kind = Tipo
effect-cells-kind-bubbles = Burbujas
effect-cells-kind-borders = Límites
effect-cells-kind-plates = Placas
effect-cells-size = Tamaño
effect-cells-offset = Desplazamiento
effect-cells-disorder = Desorden
effect-cells-contrast = Contraste
effect-cells-invert = Invertir
effect-cells-evolution = Evolución
effect-cells-seed = Semilla aleatoria
effect-cells-dark = Color oscuro
effect-cells-bright = Color claro
effect-cells-blend = Dibujar
effect-cells-blend-over = Sobre la capa
effect-cells-blend-inside = Solo donde está la capa
effect-cells-blend-alone = Sin la capa
effect-cells-amount = Cantidad

effect-checkerboard = Tablero de ajedrez
effect-checkerboard-anchor = Punto de anclaje
effect-checkerboard-width = Ancho de celda
effect-checkerboard-height = Alto de celda
effect-checkerboard-color = Color
effect-checkerboard-blend = Dibujar
effect-checkerboard-blend-over = Sobre la capa
effect-checkerboard-blend-inside = Solo donde está la capa
effect-checkerboard-blend-alone = Sin la capa
effect-checkerboard-amount = Cantidad

effect-ellipse = Elipse
effect-ellipse-center = Centro
effect-ellipse-width = Ancho
effect-ellipse-height = Alto
effect-ellipse-thickness = Grosor del anillo
effect-ellipse-feather = Calado
effect-ellipse-invert = Invertir
effect-ellipse-color = Color
effect-ellipse-blend = Dibujar
effect-ellipse-blend-over = Sobre la capa
effect-ellipse-blend-inside = Solo donde está la capa
effect-ellipse-blend-alone = Sin la capa
effect-ellipse-amount = Cantidad

effect-grid = Cuadrícula
effect-grid-anchor = Punto de anclaje
effect-grid-width = Ancho de celda
effect-grid-height = Alto de celda
effect-grid-border = Grosor de línea
effect-grid-color = Color
effect-grid-blend = Dibujar
effect-grid-blend-over = Sobre la capa
effect-grid-blend-inside = Solo donde está la capa
effect-grid-blend-alone = Sin la capa
effect-grid-amount = Cantidad

effect-lens_flare = Destello de lente
effect-lens_flare-light = Fuente de luz
effect-lens_flare-size = Tamaño
effect-lens_flare-brightness = Brillo
effect-lens_flare-color = Color
effect-lens_flare-rays = Rayos
effect-lens_flare-turn = Giro de los rayos
effect-lens_flare-ghosts = Reflejos
effect-lens_flare-blend = Modo
effect-lens_flare-blend-add = Sumar
effect-lens_flare-blend-screen = Trama
effect-lens_flare-blend-alone = Sin la capa

effect-lightning = Relámpago
effect-lightning-start = Inicio
effect-lightning-end = Fin
effect-lightning-amplitude = Amplitud
effect-lightning-detail = Detalle
effect-lightning-branches = Ramas
effect-lightning-width = Grosor de línea
effect-lightning-glow = Radio del resplandor
effect-lightning-core = Color del núcleo
effect-lightning-color = Color del resplandor
effect-lightning-evolution = Evolución
effect-lightning-seed = Semilla aleatoria
effect-lightning-blend = Dibujar
effect-lightning-blend-over = Sobre la capa
effect-lightning-blend-inside = Solo donde está la capa
effect-lightning-blend-alone = Sin la capa
effect-lightning-amount = Cantidad

effect-mask_stroke = Trazo de máscara
effect-mask_stroke-mask = Máscara
effect-mask_stroke-in_turn = Una máscara tras otra
effect-mask_stroke-color = Color
effect-mask_stroke-width = Grosor
effect-mask_stroke-softness = Suavidad
effect-mask_stroke-spacing = Espacio entre toques
effect-mask_stroke-start = Inicio
effect-mask_stroke-end = Fin
effect-mask_stroke-blend = Dibujar
effect-mask_stroke-blend-over = Sobre la capa
effect-mask_stroke-blend-inside = Solo donde está la capa
effect-mask_stroke-blend-alone = Sin la capa
effect-mask_stroke-blend-reveal = Revela la capa
effect-mask_stroke-amount = Cantidad

# Sound as a picture: how strong each pitch is, and the wave.
effect-sound_spectrum = Espectro de sonido
effect-sound_spectrum-sound = Sonido de
effect-sound_spectrum-channel = Canal
effect-sound_spectrum-channel-both = Ambos
effect-sound_spectrum-channel-left = Izquierdo
effect-sound_spectrum-channel-right = Derecho
effect-sound_spectrum-start = Inicio
effect-sound_spectrum-end = Fin
effect-sound_spectrum-form = Forma
effect-sound_spectrum-form-line = Línea
effect-sound_spectrum-form-circle = Círculo alrededor del inicio
effect-sound_spectrum-form-mask = A lo largo de una máscara
effect-sound_spectrum-mask = Máscara
effect-sound_spectrum-style = Estilo
effect-sound_spectrum-style-bars = Barras
effect-sound_spectrum-style-line = Línea
effect-sound_spectrum-style-dots = Puntos
effect-sound_spectrum-side = Lado
effect-sound_spectrum-side-both = Ambos
effect-sound_spectrum-side-above = Arriba
effect-sound_spectrum-side-below = Abajo
effect-sound_spectrum-bars = Número de barras
effect-sound_spectrum-low = Mínima frecuencia, Hz
effect-sound_spectrum-high = Máxima frecuencia, Hz
effect-sound_spectrum-scale = Repartir frecuencias
effect-sound_spectrum-scale-octaves = Por octavas
effect-sound_spectrum-scale-hertz = Uniforme en hercios
effect-sound_spectrum-range = Nivel más débil, dB bajo el máximo
effect-sound_spectrum-window = Promediar durante, ms
effect-sound_spectrum-height = Alto
effect-sound_spectrum-thickness = Grosor
effect-sound_spectrum-softness = Suavidad
effect-sound_spectrum-color = Color
effect-sound_spectrum-blend = Dibujar
effect-sound_spectrum-blend-over = Sobre la capa
effect-sound_spectrum-blend-inside = Solo donde está la capa
effect-sound_spectrum-blend-alone = Sin la capa
effect-sound_spectrum-amount = Cantidad
effect-sound_spectrum-color_end = Color a plena altura

effect-sound_wave = Onda de sonido
effect-sound_wave-sound = Sonido de
effect-sound_wave-channel = Canal
effect-sound_wave-channel-both = Ambos
effect-sound_wave-channel-left = Izquierdo
effect-sound_wave-channel-right = Derecho
effect-sound_wave-start = Inicio
effect-sound_wave-end = Fin
effect-sound_wave-form = Forma
effect-sound_wave-form-line = Línea
effect-sound_wave-form-circle = Círculo alrededor del inicio
effect-sound_wave-form-mask = A lo largo de una máscara
effect-sound_wave-mask = Máscara
effect-sound_wave-style = Estilo
effect-sound_wave-style-bars = Barras
effect-sound_wave-style-line = Línea
effect-sound_wave-style-dots = Puntos
effect-sound_wave-points = Número de puntos
effect-sound_wave-window = Duración mostrada, ms
effect-sound_wave-height = Alto
effect-sound_wave-thickness = Grosor
effect-sound_wave-softness = Suavidad
effect-sound_wave-color = Color
effect-sound_wave-blend = Dibujar
effect-sound_wave-blend-over = Sobre la capa
effect-sound_wave-blend-inside = Solo donde está la capa
effect-sound_wave-blend-alone = Sin la capa
effect-sound_wave-amount = Cantidad

effect-color_key = Quitar un color
effect-color_key-color = Color
effect-color_key-tolerance = Tolerancia
effect-color_key-softness = Suavidad
effect-color_key-invert = Solo este color
effect-color_key-shift = Mover el borde
effect-color_key-edge_softness = Suavidad del borde
effect-color_key-sides = Dejar los lados
effect-color_key-view = Mostrar
effect-color_key-view-result = Resultado
effect-color_key-view-matte = Lo que queda

effect-cryptomatte = Mate desde objetos
effect-cryptomatte-layer = Capa con objetos (Ninguna: esta)
effect-cryptomatte-group = Grupo
effect-cryptomatte-objects = Objetos
effect-cryptomatte-invert = Invertir
effect-cryptomatte-view = Mostrar
effect-cryptomatte-view-result = Resultado
effect-cryptomatte-view-matte = Lo que queda
effect-cryptomatte-view-colours = Todos los objetos en colores

effect-difference_key = Quitar por diferencia
effect-difference_key-map = Comparar con
effect-difference_key-place = Lugar de la capa
effect-difference_key-place-stretched = Estirada sobre la capa
effect-difference_key-place-in_place = En su sitio
effect-difference_key-tolerance = Tolerancia
effect-difference_key-softness = Suavidad
effect-difference_key-invert = Dejar lo igual
effect-difference_key-shift = Mover el borde
effect-difference_key-edge_softness = Suavidad del borde
effect-difference_key-sides = Dejar los lados
effect-difference_key-view = Mostrar
effect-difference_key-view-result = Resultado
effect-difference_key-view-matte = Lo que queda

effect-luma_key = Quitar por brillo
effect-luma_key-channel = Según
effect-luma_key-channel-lightness = Brillo
effect-luma_key-channel-red = Rojo
effect-luma_key-channel-green = Verde
effect-luma_key-channel-blue = Azul
effect-luma_key-low = Dejar desde
effect-luma_key-low_softness = Suave abajo
effect-luma_key-high = Dejar hasta
effect-luma_key-high_softness = Suave arriba
effect-luma_key-invert = Invertir
effect-luma_key-shift = Mover el borde
effect-luma_key-edge_softness = Suavidad del borde
effect-luma_key-sides = Dejar los lados
effect-luma_key-view = Mostrar
effect-luma_key-view-result = Resultado
effect-luma_key-view-matte = Lo que queda

effect-range_key = Quitar gama de colores
effect-range_key-hue = Tono
effect-range_key-hue_width = Amplitud
effect-range_key-saturation_low = Satur. desde
effect-range_key-saturation_high = Satur. hasta
effect-range_key-brightness_low = Brillo desde
effect-range_key-brightness_high = Brillo hasta
effect-range_key-softness = Suavidad
effect-range_key-invert = Solo esta gama
effect-range_key-shift = Mover el borde
effect-range_key-edge_softness = Suavidad del borde
effect-range_key-sides = Dejar los lados
effect-range_key-view = Mostrar
effect-range_key-view-result = Resultado
effect-range_key-view-matte = Lo que queda

effect-screen_key = Quitar fondo verde
effect-screen_key-color = Color fondo
effect-screen_key-protect = Proteger el resto
effect-screen_key-gain = Fuerza
effect-screen_key-edge = Ancho del borde
effect-screen_key-clip_black = Transparente hasta
effect-screen_key-clip_white = Opaco desde
effect-screen_key-shift = Mover el borde
effect-screen_key-edge_softness = Suavidad del borde
effect-screen_key-sides = Dejar los lados
effect-screen_key-view = Mostrar
effect-screen_key-view-result = Resultado
effect-screen_key-view-matte = Lo que queda

effect-spill = Quitar reflejo del fondo
effect-spill-color = Color fondo
effect-spill-amount = Cantidad
effect-spill-protect = Proteger el resto
effect-spill-keep_light = Conservar luminosidad
effect-spill-tint = Color de la luz

effect-fractal_noise = Ruido fractal
effect-fractal_noise-kind = Tipo
effect-fractal_noise-kind-basic = Básico
effect-fractal_noise-kind-turbulent = Turbulento
effect-fractal_noise-kind-ridged = Crestas
effect-fractal_noise-invert = Invertir
effect-fractal_noise-contrast = Contraste
effect-fractal_noise-brightness = Brillo
effect-fractal_noise-size = Tamaño
effect-fractal_noise-stretch = Estiramiento
effect-fractal_noise-rotation = Rotación
effect-fractal_noise-offset = Desplazamiento
effect-fractal_noise-complexity = Complejidad
effect-fractal_noise-influence = Fuerza detalle
effect-fractal_noise-detail = Tamaño detalle
effect-fractal_noise-evolution = Evolución
effect-fractal_noise-cycle = Ciclo en vueltas
effect-fractal_noise-seed = Semilla aleatoria
effect-fractal_noise-amount = Cantidad

effect-dust_and_scratches = Polvo y rayas
effect-dust_and_scratches-radius = Radio
effect-dust_and_scratches-threshold = Umbral

effect-grain = Añadir grano
effect-grain-amount = Cantidad
effect-grain-size = Tamaño
effect-grain-color = Color
effect-grain-shadows = Sombras
effect-grain-midtones = Medios tonos
effect-grain-highlights = Luces
effect-grain-moves = Nuevo en cada fotograma
effect-grain-seed = Semilla aleatoria

effect-match_grain = Igualar grano
effect-match_grain-like = Grano como
effect-match_grain-place = Posición
effect-match_grain-place-stretched = Estirada sobre la capa
effect-match_grain-place-in_place = Como en la composición
effect-match_grain-amount = Cantidad
effect-match_grain-color = Color
effect-match_grain-moves = Nuevo en cada fotograma
effect-match_grain-seed = Semilla aleatoria

effect-median = Mediana
effect-median-radius = Radio
effect-median-alpha = También el alfa

effect-noise = Ruido
effect-noise-amount = Cantidad
effect-noise-kind = Tipo
effect-noise-kind-even = Uniforme
effect-noise-kind-bell = Gaussiano
effect-noise-color = En color
effect-noise-moves = Nuevo en cada fotograma
effect-noise-seed = Semilla aleatoria

effect-remove_grain = Quitar grano
effect-remove_grain-amount = De brillo
effect-remove_grain-color = De color
effect-remove_grain-frames = Usar fotogramas vecinos
effect-remove_grain-view = Mostrar
effect-remove_grain-view-result = Resultado
effect-remove_grain-view-grain = Lo que se quita

effects-no-layer = Ninguna
effects-no-objects = No hay objetos en el archivo
effects-this-layer = Esta capa
effects-all-masks = Todas las máscaras
effects-no-mask = Sin máscara
effects-no-masks = Aún no hay máscaras
effects-mask-gone = Máscara eliminada
effects-is-on = Activado
effects-off = Desactivado
effects-names-hint = Uno por línea

effect-angle_control = Control de ángulo
effect-angle_control-angle = Ángulo

effect-checkbox_control = Control de casilla
effect-checkbox_control-checkbox = Casilla

effect-color_control = Control de color
effect-color_control-color = Color

effect-dropdown_menu_control = Control de menú
effect-dropdown_menu_control-menu = Menú
effect-dropdown_menu_control-items = Elementos

effect-layer_control = Control de capa
effect-layer_control-layer = Capa

effect-point_control = Control de punto
effect-point_control-point = Punto

effect-slider_control = Control deslizante
effect-slider_control-slider = Deslizador

effect-channels = Intercambiar canales
effect-channels-red = Rojo desde
effect-channels-red-red = Rojo
effect-channels-red-green = Verde
effect-channels-red-blue = Azul
effect-channels-red-alpha = Opacidad
effect-channels-red-lightness = Brillo
effect-channels-red-other_red = Rojo de la otra
effect-channels-red-other_green = Verde de la otra
effect-channels-red-other_blue = Azul de la otra
effect-channels-red-other_alpha = Opacidad de la otra
effect-channels-red-other_lightness = Brillo de la otra
effect-channels-red-full = Todo
effect-channels-red-none = Nada
effect-channels-green = Verde desde
effect-channels-green-red = Rojo
effect-channels-green-green = Verde
effect-channels-green-blue = Azul
effect-channels-green-alpha = Opacidad
effect-channels-green-lightness = Brillo
effect-channels-green-other_red = Rojo de la otra
effect-channels-green-other_green = Verde de la otra
effect-channels-green-other_blue = Azul de la otra
effect-channels-green-other_alpha = Opacidad de la otra
effect-channels-green-other_lightness = Brillo de la otra
effect-channels-green-full = Todo
effect-channels-green-none = Nada
effect-channels-blue = Azul desde
effect-channels-blue-red = Rojo
effect-channels-blue-green = Verde
effect-channels-blue-blue = Azul
effect-channels-blue-alpha = Opacidad
effect-channels-blue-lightness = Brillo
effect-channels-blue-other_red = Rojo de la otra
effect-channels-blue-other_green = Verde de la otra
effect-channels-blue-other_blue = Azul de la otra
effect-channels-blue-other_alpha = Opacidad de la otra
effect-channels-blue-other_lightness = Brillo de la otra
effect-channels-blue-full = Todo
effect-channels-blue-none = Nada
effect-channels-alpha = Opacidad desde
effect-channels-alpha-red = Rojo
effect-channels-alpha-green = Verde
effect-channels-alpha-blue = Azul
effect-channels-alpha-alpha = Opacidad
effect-channels-alpha-lightness = Brillo
effect-channels-alpha-other_red = Rojo de la otra
effect-channels-alpha-other_green = Verde de la otra
effect-channels-alpha-other_blue = Azul de la otra
effect-channels-alpha-other_alpha = Opacidad de la otra
effect-channels-alpha-other_lightness = Brillo de la otra
effect-channels-alpha-full = Todo
effect-channels-alpha-none = Nada
effect-channels-map = Otra capa
effect-channels-place = Lugar de la capa
effect-channels-place-stretched = Estirada sobre la capa
effect-channels-place-in_place = En su sitio

effect-channel_space = Canales como tono o brillo
effect-channel_space-space = Los canales pasan a
effect-channel_space-space-hsl = Tono, saturación, luminosidad
effect-channel_space-space-hsv = Tono, saturación, valor
effect-channel_space-space-yuv = YUV
effect-channel_space-back = Volver a rojo, verde, azul

effect-invert = Invertir
effect-invert-channel = Canal
effect-invert-channel-rgb = Todos los colores
effect-invert-channel-red = Rojo
effect-invert-channel-green = Verde
effect-invert-channel-blue = Azul
effect-invert-channel-alpha = Opacidad
effect-invert-channel-lightness = Claridad
effect-invert-amount = Cantidad

effect-layer_matte = Mate desde una capa
effect-layer_matte-map = Capa (Ninguna: esta)
effect-layer_matte-place = Lugar de la capa
effect-layer_matte-place-stretched = Estirada sobre la capa
effect-layer_matte-place-in_place = En su sitio
effect-layer_matte-channel = Mate según
effect-layer_matte-channel-alpha = Opacidad
effect-layer_matte-channel-lightness = Brillo
effect-layer_matte-channel-red = Rojo
effect-layer_matte-channel-green = Verde
effect-layer_matte-channel-blue = Azul
effect-layer_matte-invert = Al revés
effect-layer_matte-keep_own = Respetar alfa

effect-unmult = Quitar el negro
effect-unmult-black = Negro hasta

effect-matte_clean = Limpiar mate
effect-matte_clean-clip_black = Transparente hasta
effect-matte_clean-clip_white = Opaco desde
effect-matte_clean-specks = Motas hasta
effect-matte_clean-holes = Huecos hasta
effect-matte_clean-view = Mostrar
effect-matte_clean-view-result = Resultado
effect-matte_clean-view-matte = Mate

effect-matte_edge = Borde del mate
effect-matte_edge-shift = Mover el borde
effect-matte_edge-softness = Suavidad
effect-matte_edge-second_shift = Después moverlo otra vez
effect-matte_edge-sides = Dejar los lados
effect-matte_edge-view = Mostrar
effect-matte_edge-view-result = Resultado
effect-matte_edge-view-matte = Mate

effect-matte_steady = Estabilizar mate
effect-matte_steady-frames = Fotogramas a cada lado
effect-matte_steady-amount = Cantidad
effect-matte_steady-limit = Temblor máximo
effect-matte_steady-view = Mostrar
effect-matte_steady-view-result = Resultado
effect-matte_steady-view-matte = Mate

# Echoes come after the layer, or before it if the seconds are negative.
effect-echo = Eco
effect-echo-delay = Intervalo (s)
effect-echo-count = Repeticiones
effect-echo-strength = Fuerza inicial
effect-echo-fade = Pérdida por eco
effect-echo-mode = Superposición
effect-echo-mode-behind = Detrás de la capa
effect-echo-mode-in_front = Delante de la capa
effect-echo-mode-add = Sumar
effect-echo-mode-screen = Trama
effect-echo-mode-lighter = Lo más claro
effect-echo-mode-darker = Lo más oscuro
effect-echo-mode-average = Promedio

# Choppy movement: fewer pictures a second than the composition has.
# For film that was shot with a short exposure, or drawn.
effect-motion_trail = Desenfoque de movimiento de la imagen
effect-motion_trail-shutter = Ángulo del obturador

effect-posterize_time = Movimiento a saltos
effect-posterize_time-rate = Imágenes/s

effect-time_displacement = Desplazamiento en el tiempo
effect-time_displacement-map = Mapa (Ninguna: esta capa)
effect-time_displacement-place = Lugar del mapa
effect-time_displacement-place-stretched = Estirado sobre la capa
effect-time_displacement-place-in_place = En su sitio
effect-time_displacement-time = Segundos B/N
effect-time_displacement-steps = Momentos/s
effect-time_displacement-mix = Fundir momentos
