# SPDX-License-Identifier: GPL-3.0-only
# Effects: effect-<effect> is its name, effect-<effect>-<parameter> that of a parameter, and
# with -<item> after it that of a choice in a menu.

effects-category-blur = Desenfocar y enfocar
effects-category-channel = Canales
effects-category-color = Color
effects-category-control = Controles para expresiones
effects-category-distort = Distorsionar
effects-category-generate = Generar
effects-category-noise = Ruido y grano
effects-category-stylize = Estilizar
effects-category-transition = Transiciones

effects-search = Buscar efectos y ajustes
effects-presets = Mis ajustes
effects-apply = Aplicar a las capas seleccionadas
effects-add = Añadir un efecto
effects-on = El efecto está activado
effects-reset = Restablecer
effects-pick-layer = Seleccione una capa con imagen
effects-none = No hay efectos
effects-none-hint = Arrastre uno aquí o añádalo con el signo más
effects-no-picture = Esta capa no tiene imagen que cambiar, pero puede tener controles para expresiones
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

effect-magnify = Lupa
effect-magnify-center = Centro
effect-magnify-magnification = Aumento
effect-magnify-size = Tamaño
effect-magnify-shape = Forma
effect-magnify-shape-circle = Círculo
effect-magnify-shape-square = Cuadrado
effect-magnify-feather = Calado
effect-magnify-opacity = Opacidad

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

effects-no-layer = Ninguna
effects-this-layer = Esta capa
effects-all-masks = Todas las máscaras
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
