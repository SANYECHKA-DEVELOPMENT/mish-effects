# SPDX-License-Identifier: GPL-3.0-only
# Effects: effect-<effect> is its name, effect-<effect>-<parameter> that of a parameter, and
# with -<item> after it that of a choice in a menu.

effects-category-blur = Розмиття та різкість
effects-category-channel = Канали
effects-category-color = Колір
effects-category-control = Керування виразами
effects-category-distort = Спотворення
effects-category-generate = Генерація
effects-category-key = Кеїнг
effects-category-noise = Шум і зерно
effects-category-stylize = Стилізація
effects-category-time = Час
effects-category-transition = Переходи

effects-search = Пошук ефектів і пресетів
effects-presets = Мої пресети
effects-apply = Застосувати до вибраних шарів
effects-add = Додати ефект
effects-on = Ефект увімкнено
effects-show-times = Показати, скільки часу займає кожен ефект
pick-color = Взяти колір із зображення
pick-objects = Вибрати об’єкти на зображенні
effects-reset = Скинути
effects-pick-layer = Виберіть шар із зображенням
effects-none = Ефектів немає
effects-none-hint = Перетягніть ефект сюди або додайте кнопкою «плюс»
effects-no-picture = У цього шару немає зображення, але можна додати керування виразами
effects-only-sound = Цей шар лише звучить. Щоб побачити звук, додайте «Спектр звуку» або «Хвиля звуку» з розділу «Генерація». Можна додати й керування виразами
effects-locked = Шар заблоковано
effects-unknown = У цій версії програми немає такого ефекту. У проєкті він збережеться як є
effects-preset-title = Зберегти пресет
effects-preset-replaces = Замінить пресет із такою назвою
effects-preset-saved = Пресет збережено: { $name }
effects-preset-failed = Не вдалося змінити пресет: { $why }
effects-delete-preset = Видалити пресет
effects-delete-for-good = Видалити назавжди
effects-broken-presets = { $n ->
    [one] Не читається { $n } файл пресету
    [few] Не читаються { $n } файли пресетів
   *[many] Не читаються { $n } файлів пресетів
}

curve-add = Додати точку
curve-point = Точка { $n }
curve-input = Вхід
curve-output = Вихід
curve-delete = Видалити точку
curve-straight = Випрямити
wheel-hue = Тон
wheel-strength = Сила
wheel-middle = До середини
effects-histogram = Гістограма

table-choose = Вибрати файл…
table-missing = Файл { $file } не знайдено, ефект нічого не змінює
table-unreadable = Не вдалося прочитати { $file } як LUT, ефект нічого не змінює

effect-box_blur = Розмиття за квадратом
effect-box_blur-radius = Радіус
effect-box_blur-iterations = Повтори
effect-box_blur-directions = Напрямки
effect-box_blur-directions-both = Обидва
effect-box_blur-directions-across = По горизонталі
effect-box_blur-directions-down = По вертикалі
effect-box_blur-keep_shape = Зберегти краї

effect-channel_blur = Розмиття за каналами
effect-channel_blur-red = Радіус червоного
effect-channel_blur-green = Радіус зеленого
effect-channel_blur-blue = Радіус синього
effect-channel_blur-alpha = Радіус непрозорості
effect-channel_blur-directions = Напрямки
effect-channel_blur-directions-both = Обидва
effect-channel_blur-directions-across = По горизонталі
effect-channel_blur-directions-down = По вертикалі

effect-directional_blur = Спрямоване розмиття
effect-directional_blur-direction = Напрямок
effect-directional_blur-length = Довжина

effect-gaussian_blur = Розмиття за Гаусом
effect-gaussian_blur-radius = Радіус
effect-gaussian_blur-directions = Напрямки
effect-gaussian_blur-directions-both = Обидва
effect-gaussian_blur-directions-across = По горизонталі
effect-gaussian_blur-directions-down = По вертикалі
effect-gaussian_blur-keep_shape = Зберегти краї

effect-lens_blur = Розмиття об’єктива
effect-lens_blur-radius = Радіус
effect-lens_blur-shape = Форма отвору
effect-lens_blur-shape-circle = Коло
effect-lens_blur-shape-three = 3 пелюстки
effect-lens_blur-shape-four = 4 пелюстки
effect-lens_blur-shape-five = 5 пелюсток
effect-lens_blur-shape-six = 6 пелюсток
effect-lens_blur-shape-seven = 7 пелюсток
effect-lens_blur-shape-eight = 8 пелюсток
effect-lens_blur-rotation = Поворот
effect-lens_blur-roundness = Округлість
effect-lens_blur-highlights = Сила відблисків
effect-lens_blur-threshold = Поріг відблисків
effect-lens_blur-map = Карта глибини
effect-lens_blur-place = Положення карти
effect-lens_blur-place-stretched = Розтягнути на шар
effect-lens_blur-place-in_place = На своєму місці
effect-lens_blur-focus = Глибина у фокусі

effect-map_blur = Розмиття за картою
effect-map_blur-radius = Радіус
effect-map_blur-map = Шар-карта
effect-map_blur-place = Положення карти
effect-map_blur-place-stretched = Розтягнути на шар
effect-map_blur-place-in_place = На своєму місці
effect-map_blur-invert = Розмивати темне

effect-sharpen = Різкість
effect-sharpen-amount = Величина
effect-sharpen-radius = Радіус
effect-sharpen-threshold = Поріг

effect-spin_blur = Кругове розмиття
effect-spin_blur-center = Центр
effect-spin_blur-angle = Кут

effect-surface_blur = Розмиття зі збереженням країв
effect-surface_blur-radius = Радіус
effect-surface_blur-threshold = Поріг
effect-surface_blur-view = Показати
effect-surface_blur-view-picture = Зображення
effect-surface_blur-view-edges = Краї
effect-surface_blur-view-both = Краї поверх зображення

effect-zoom_blur = Розмиття від центру
effect-zoom_blur-center = Центр
effect-zoom_blur-amount = Величина

effect-auto_tones = Автотони
effect-auto_tones-way = Знаходити
effect-auto_tones-way-levels = Рівні
effect-auto_tones-way-contrast = Контраст
effect-auto_tones-way-color = Колір
effect-auto_tones-cut_black = Відсікти чорного
effect-auto_tones-cut_white = Відсікти білого
effect-auto_tones-amount = Ступінь

effect-color_balance = Баланс кольорів
effect-color_balance-shadow_red = Тіні: Червоний
effect-color_balance-shadow_green = Тіні: Зелений
effect-color_balance-shadow_blue = Тіні: Синій
effect-color_balance-middle_red = Середні: Червоний
effect-color_balance-middle_green = Середні: Зелений
effect-color_balance-middle_blue = Середні: Синій
effect-color_balance-light_red = Світлі: Червоний
effect-color_balance-light_green = Світлі: Зелений
effect-color_balance-light_blue = Світлі: Синій
effect-color_balance-keep_light = Зберігати яскравість

effect-curves = Криві
effect-curves-all = Усі кольори
effect-curves-red = Червоний
effect-curves-green = Зелений
effect-curves-blue = Синій
effect-curves-alpha = Альфа

effect-exposure = Експозиція
effect-exposure-stops = Стопи
effect-exposure-offset = Зсув
effect-exposure-gamma = Гамма
effect-exposure-red_stops = Червоний: стопи
effect-exposure-red_offset = Червоний: зсув
effect-exposure-red_gamma = Червоний: гамма
effect-exposure-green_stops = Зелений: стопи
effect-exposure-green_offset = Зелений: зсув
effect-exposure-green_gamma = Зелений: гамма
effect-exposure-blue_stops = Синій: стопи
effect-exposure-blue_offset = Синій: зсув
effect-exposure-blue_gamma = Синій: гамма

effect-grade = Корекція кольору
effect-grade-section_white = Баланс білого
effect-grade-temperature = Температура
effect-grade-tint = Відтінок
effect-grade-section_tones = Тони
effect-grade-exposure = Експозиція
effect-grade-contrast = Контраст
effect-grade-highlights = Світло
effect-grade-shadows = Тіні
effect-grade-whites = Білі
effect-grade-blacks = Чорні
effect-grade-saturation = Насиченість
effect-grade-vibrance = Барвистість
effect-grade-section_curves = Криві
effect-grade-curve = Крива: усі кольори
effect-grade-curve_red = Крива: червоний
effect-grade-curve_green = Крива: зелений
effect-grade-curve_blue = Крива: синій
effect-grade-section_wheels = Колірні кола
effect-grade-shadow_wheel = Тіні: відтінок
effect-grade-shadow_level = Тіні: яскравість
effect-grade-middle_wheel = Середні тони: відтінок
effect-grade-middle_level = Середні тони: яскравість
effect-grade-light_wheel = Світло: відтінок
effect-grade-light_level = Світло: яскравість
effect-grade-section_second = Другий колір
effect-grade-second = Другий колір
effect-grade-second_color = Який колір
effect-grade-second_hue = Охоплення за тоном
effect-grade-second_strength = Охоплення за насиченістю
effect-grade-second_light = Охоплення за яскравістю
effect-grade-second_softness = М’якість охоплення
effect-grade-second_turn = Другий: тон
effect-grade-second_saturation = Другий: насиченість
effect-grade-second_exposure = Другий: експозиція
effect-grade-second_show = Показати вибране
effect-grade-section_vignette = Віньєтка
effect-grade-vignette = Віньєтка
effect-grade-vignette_size = Віньєтка: розмір
effect-grade-vignette_round = Віньєтка: округлість
effect-grade-vignette_softness = Віньєтка: м’якість

effect-hue_saturation = Відтінок/Насиченість
effect-hue_saturation-range = Кольори
effect-hue_saturation-range-all = Усі
effect-hue_saturation-range-reds = Червоні
effect-hue_saturation-range-yellows = Жовті
effect-hue_saturation-range-greens = Зелені
effect-hue_saturation-range-cyans = Блакитні
effect-hue_saturation-range-blues = Сині
effect-hue_saturation-range-magentas = Пурпурові
effect-hue_saturation-hue = Відтінок
effect-hue_saturation-saturation = Насиченість
effect-hue_saturation-lightness = Яскравість
effect-hue_saturation-colorize = Тонувати
effect-hue_saturation-range_shift = Зсув діапазону
effect-hue_saturation-range_width = Ширина діапазону
effect-hue_saturation-range_softness = М’якість діапазону

effect-levels = Рівні
effect-levels-channel = Канал
effect-levels-channel-all = Усі кольори
effect-levels-channel-red = Червоний
effect-levels-channel-green = Зелений
effect-levels-channel-blue = Синій
effect-levels-channel-alpha = Альфа
effect-levels-black = Вхід: чорний
effect-levels-white = Вхід: білий
effect-levels-gamma = Гамма
effect-levels-out_black = Вихід: чорний
effect-levels-out_white = Вихід: білий
effect-levels-clip_black = Обрізати чорний
effect-levels-clip_white = Обрізати білий

effect-lut = Застосувати LUT
effect-lut-file = Файл
effect-lut-amount = Величина

effect-photo_filter = Фотофільтр
effect-photo_filter-color = Колір
effect-photo_filter-density = Щільність
effect-photo_filter-keep_light = Зберігати яскравість

effect-shadows_highlights = Тіні/Світло
effect-shadows_highlights-shadows = Тіні
effect-shadows_highlights-shadow_tones = Охоплення тіней
effect-shadows_highlights-highlights = Світло
effect-shadows_highlights-highlight_tones = Охоплення світла
effect-shadows_highlights-radius = Радіус
effect-shadows_highlights-color = Сила кольору

effect-tint = Тонування
effect-tint-black = Чорний стає
effect-tint-white = Білий стає
effect-tint-amount = Величина

effect-tritone = Тритон
effect-tritone-shadows = Тіні
effect-tritone-middle = Середні тони
effect-tritone-highlights = Світлі тони
effect-tritone-amount = Величина

effect-fill = Заливка
effect-fill-color = Колір
effect-fill-amount = Величина

effect-four_colors = Градієнт із 4 кольорів
effect-four_colors-point_1 = Точка 1
effect-four_colors-color_1 = Колір 1
effect-four_colors-point_2 = Точка 2
effect-four_colors-color_2 = Колір 2
effect-four_colors-point_3 = Точка 3
effect-four_colors-color_3 = Колір 3
effect-four_colors-point_4 = Точка 4
effect-four_colors-color_4 = Колір 4
effect-four_colors-softness = М’якість
effect-four_colors-scatter = Розсіювання
effect-four_colors-amount = Величина

effect-gradient = Градієнт
effect-gradient-start = Початок
effect-gradient-start_color = Колір на початку
effect-gradient-end = Кінець
effect-gradient-end_color = Колір у кінці
effect-gradient-shape = Форма
effect-gradient-shape-linear = Лінійний градієнт
effect-gradient-shape-radial = Радіальний градієнт
effect-gradient-scatter = Розсіювання
effect-gradient-amount = Величина

effect-drop_shadow = Тінь
effect-drop_shadow-color = Колір
effect-drop_shadow-opacity = Непрозорість
effect-drop_shadow-direction = Напрямок
effect-drop_shadow-distance = Відстань
effect-drop_shadow-softness = М’якість
effect-drop_shadow-only = Лише тінь

effect-glow = Світіння
effect-glow-threshold = Поріг
effect-glow-radius = Радіус
effect-glow-intensity = Інтенсивність
effect-glow-colors = Кольори
effect-glow-colors-own = Шару
effect-glow-colors-chosen = Вибраний
effect-glow-color = Колір
effect-glow-mode = Накладання
effect-glow-mode-add = Додавання
effect-glow-mode-screen = Екран
effect-glow-only = Лише світіння

effect-mirror = Дзеркало
effect-mirror-center = Центр
effect-mirror-angle = Кут

effect-offset = Зсув
effect-offset-center = Новий центр
effect-offset-original = Оригінал

effect-gradient_wipe = Градієнтна шторка
effect-gradient_wipe-completion = Завершення
effect-gradient_wipe-softness = М’якість
effect-gradient_wipe-invert = Спочатку світле
effect-gradient_wipe-map = Шар-карта
effect-gradient_wipe-place = Положення карти
effect-gradient_wipe-place-stretched = Розтягнути на шар
effect-gradient_wipe-place-in_place = На своєму місці

effect-linear_wipe = Лінійна шторка
effect-linear_wipe-completion = Завершення
effect-linear_wipe-angle = Напрямок
effect-linear_wipe-feather = Розтушування

effect-radial_wipe = Радіальна шторка
effect-radial_wipe-completion = Завершення
effect-radial_wipe-start = Початковий кут
effect-radial_wipe-center = Центр
effect-radial_wipe-way = Хід
effect-radial_wipe-way-clockwise = За годинниковою стрілкою
effect-radial_wipe-way-counterclockwise = Проти годинникової стрілки
effect-radial_wipe-way-both = В обидва боки
effect-radial_wipe-feather = Розтушування

effect-motion_tile = Плитка
effect-motion_tile-center = Центр плитки
effect-motion_tile-tile_width = Ширина плитки
effect-motion_tile-tile_height = Висота плитки
effect-motion_tile-output_width = Ширина виводу
effect-motion_tile-output_height = Висота виводу
effect-motion_tile-mirror = Дзеркальні краї
effect-motion_tile-phase = Фаза
effect-motion_tile-rows = Зсувати рядки

effect-transform = Трансформація
effect-transform-anchor = Опорна точка
effect-transform-position = Позиція
effect-transform-uniform = Пропорційно
effect-transform-scale = Масштаб
effect-transform-scale_width = Масштаб шир.
effect-transform-skew = Нахил
effect-transform-skew_axis = Вісь нахилу
effect-transform-rotation = Поворот
effect-transform-opacity = Непрозорість

effect-bend = Вигин
effect-bend-kind = Форма
effect-bend-kind-arc = Дуга
effect-bend-kind-arc_lower = Нижній край
effect-bend-kind-arc_upper = Верхній край
effect-bend-kind-arch = Арка
effect-bend-kind-bulge = Бочка
effect-bend-kind-flag = Прапор
effect-bend-kind-wave = Хвиля всередині
effect-bend-kind-fish = Риба
effect-bend-kind-rise = Підйом
effect-bend-kind-inflate = Роздути
effect-bend-kind-squeeze = Стиснути
effect-bend-axis = Уздовж
effect-bend-axis-across = Ширини
effect-bend-axis-down = Висоти
effect-bend-bend = Сила вигину
effect-bend-horizontal = Нахил убік
effect-bend-vertical = Нахил назад

effect-bulge = Опуклість
effect-bulge-center = Центр
effect-bulge-horizontal = Радіус по горизонталі
effect-bulge-vertical = Радіус по вертикалі
effect-bulge-amount = Величина

effect-corner_pin = Закріплення кутів
effect-corner_pin-upper_left = Верхній лівий
effect-corner_pin-upper_right = Верхній правий
effect-corner_pin-lower_left = Нижній лівий
effect-corner_pin-lower_right = Нижній правий

effect-displacement_map = Карта зміщення
effect-displacement_map-map = Шар-карта
effect-displacement_map-place = Положення карти
effect-displacement_map-place-stretched = Розтягнути на шар
effect-displacement_map-place-in_place = На своєму місці
effect-displacement_map-horizontal_by = По горизонталі від
effect-displacement_map-horizontal_by-red = Червоний
effect-displacement_map-horizontal_by-green = Зелений
effect-displacement_map-horizontal_by-blue = Синій
effect-displacement_map-horizontal_by-alpha = Альфа
effect-displacement_map-horizontal_by-luminance = Яскравість
effect-displacement_map-horizontal_by-lightness = Світлота
effect-displacement_map-horizontal_by-saturation = Насиченість
effect-displacement_map-horizontal_by-hue = Відтінок
effect-displacement_map-horizontal_by-off = Вимкнено
effect-displacement_map-horizontal = По горизонталі, найбільше
effect-displacement_map-vertical_by = По вертикалі від
effect-displacement_map-vertical_by-red = Червоний
effect-displacement_map-vertical_by-green = Зелений
effect-displacement_map-vertical_by-blue = Синій
effect-displacement_map-vertical_by-alpha = Альфа
effect-displacement_map-vertical_by-luminance = Яскравість
effect-displacement_map-vertical_by-lightness = Світлота
effect-displacement_map-vertical_by-saturation = Насиченість
effect-displacement_map-vertical_by-hue = Відтінок
effect-displacement_map-vertical_by-off = Вимкнено
effect-displacement_map-vertical = По вертикалі, найбільше
effect-displacement_map-wrap = Переносити через край

effect-lens_distortion = Спотворення об’єктива
effect-lens_distortion-field_of_view = Кут огляду
effect-lens_distortion-reverse = Випрямити
effect-lens_distortion-along = Вимірювати за
effect-lens_distortion-along-width = Ширина
effect-lens_distortion-along-height = Висота
effect-lens_distortion-along-diagonal = Діагональ
effect-lens_distortion-center = Центр

effect-magnify = Лупа
effect-magnify-center = Центр
effect-magnify-magnification = Збільшення
effect-magnify-size = Розмір
effect-magnify-shape = Форма
effect-magnify-shape-circle = Коло
effect-magnify-shape-square = Квадрат
effect-magnify-feather = Розтушування
effect-magnify-opacity = Непрозорість

effect-polar = Полярні координати
effect-polar-kind = Перетворення
effect-polar-kind-to_disc = Шар у коло
effect-polar-kind-to_flat = Коло в шар
effect-polar-amount = Величина

effect-ripple = Кола на воді
effect-ripple-center = Центр
effect-ripple-radius = Радіус
effect-ripple-kind = Тип
effect-ripple-kind-straight = Прямі
effect-ripple-kind-round = Із завихренням
effect-ripple-width = Ширина хвилі
effect-ripple-height = Висота хвилі
effect-ripple-phase = Фаза

# For film from a camera that takes a picture row by row: what moves leans over.
effect-rolling_shutter = Виправити ковзний затвор
effect-rolling_shutter-rate = Час від першого рядка до останнього
effect-rolling_shutter-scan = Останній рядок
effect-rolling_shutter-scan-down = Унизу
effect-rolling_shutter-scan-up = Угорі
effect-rolling_shutter-scan-right = Праворуч
effect-rolling_shutter-scan-left = Ліворуч
effect-rolling_shutter-method = Виправляти за
effect-rolling_shutter-method-camera = Рухом камери
effect-rolling_shutter-method-pixels = Рухом кожного пікселя
effect-rolling_shutter-fill = Заповнити краї

effect-spherize = Сфера
effect-spherize-center = Центр
effect-spherize-radius = Радіус
effect-spherize-amount = Величина

effect-turbulent_displace = Турбулентне зміщення
effect-turbulent_displace-kind = Тип
effect-turbulent_displace-kind-turbulent = Турбулентний
effect-turbulent_displace-kind-twist = Скручування
effect-turbulent_displace-kind-bulge = Опуклість
effect-turbulent_displace-kind-horizontal = По горизонталі
effect-turbulent_displace-kind-vertical = По вертикалі
effect-turbulent_displace-amount = Величина
effect-turbulent_displace-size = Розмір
effect-turbulent_displace-offset = Зсув
effect-turbulent_displace-complexity = Складність
effect-turbulent_displace-evolution = Розвиток
effect-turbulent_displace-seed = Випадкове число
effect-turbulent_displace-pin = Нерухомі краї
effect-turbulent_displace-pin-none = Немає
effect-turbulent_displace-pin-all = Усі
effect-turbulent_displace-pin-sides = Лівий і правий
effect-turbulent_displace-pin-top_bottom = Верхній і нижній
effect-turbulent_displace-pin-left = Лівий
effect-turbulent_displace-pin-top = Верхній
effect-turbulent_displace-pin-right = Правий
effect-turbulent_displace-pin-bottom = Нижній

effect-twirl = Закручування
effect-twirl-center = Центр
effect-twirl-radius = Радіус
effect-twirl-angle = Кут

effect-wave = Хвиля
effect-wave-kind = Тип
effect-wave-kind-sine = Синус
effect-wave-kind-triangle = Трикутник
effect-wave-kind-square = Прямокутник
effect-wave-kind-sawtooth = Пилкоподібна
effect-wave-kind-circles = Півкола
effect-wave-kind-noise = Випадкова
effect-wave-height = Висота хвилі
effect-wave-width = Ширина хвилі
effect-wave-direction = Напрямок
effect-wave-phase = Фаза
effect-wave-pin = Нерухомі краї
effect-wave-pin-none = Немає
effect-wave-pin-all = Усі
effect-wave-pin-sides = Лівий і правий
effect-wave-pin-top_bottom = Верхній і нижній
effect-wave-pin-left = Лівий
effect-wave-pin-top = Верхній
effect-wave-pin-right = Правий
effect-wave-pin-bottom = Нижній

effect-beam = Промінь
effect-beam-start = Початок
effect-beam-end = Кінець
effect-beam-length = Довжина
effect-beam-time = Час
effect-beam-start_width = Товщина на початку
effect-beam-end_width = Товщина в кінці
effect-beam-softness = М’якість
effect-beam-inside = Колір усередині
effect-beam-outside = Колір краю
effect-beam-blend = Малювати
effect-beam-blend-over = Поверх шару
effect-beam-blend-inside = Лише на шарі
effect-beam-blend-alone = Без шару
effect-beam-amount = Величина

effect-cells = Клітини
effect-cells-kind = Тип
effect-cells-kind-bubbles = Бульбашки
effect-cells-kind-borders = Межі
effect-cells-kind-plates = Плитки
effect-cells-size = Розмір
effect-cells-offset = Зсув
effect-cells-disorder = Безлад
effect-cells-contrast = Контраст
effect-cells-invert = Інвертувати
effect-cells-evolution = Розвиток
effect-cells-seed = Випадкове число
effect-cells-dark = Темний колір
effect-cells-bright = Світлий колір
effect-cells-blend = Малювати
effect-cells-blend-over = Поверх шару
effect-cells-blend-inside = Лише на шарі
effect-cells-blend-alone = Без шару
effect-cells-amount = Величина

effect-checkerboard = Шахівниця
effect-checkerboard-anchor = Опорна точка
effect-checkerboard-width = Ширина клітинки
effect-checkerboard-height = Висота клітинки
effect-checkerboard-color = Колір
effect-checkerboard-blend = Малювати
effect-checkerboard-blend-over = Поверх шару
effect-checkerboard-blend-inside = Лише на шарі
effect-checkerboard-blend-alone = Без шару
effect-checkerboard-amount = Величина

effect-ellipse = Еліпс
effect-ellipse-center = Центр
effect-ellipse-width = Ширина
effect-ellipse-height = Висота
effect-ellipse-thickness = Товщина кільця
effect-ellipse-feather = Розтушування
effect-ellipse-invert = Інвертувати
effect-ellipse-color = Колір
effect-ellipse-blend = Малювати
effect-ellipse-blend-over = Поверх шару
effect-ellipse-blend-inside = Лише на шарі
effect-ellipse-blend-alone = Без шару
effect-ellipse-amount = Величина

effect-grid = Сітка
effect-grid-anchor = Опорна точка
effect-grid-width = Ширина клітинки
effect-grid-height = Висота клітинки
effect-grid-border = Товщина ліній
effect-grid-color = Колір
effect-grid-blend = Малювати
effect-grid-blend-over = Поверх шару
effect-grid-blend-inside = Лише на шарі
effect-grid-blend-alone = Без шару
effect-grid-amount = Величина

effect-lens_flare = Відблиск об’єктива
effect-lens_flare-light = Джерело світла
effect-lens_flare-size = Розмір
effect-lens_flare-brightness = Яскравість
effect-lens_flare-color = Колір
effect-lens_flare-rays = Промені
effect-lens_flare-turn = Поворот променів
effect-lens_flare-ghosts = Відбиття
effect-lens_flare-blend = Накладання
effect-lens_flare-blend-add = Додавання
effect-lens_flare-blend-screen = Екран
effect-lens_flare-blend-alone = Без шару

effect-lightning = Блискавка
effect-lightning-start = Початок
effect-lightning-end = Кінець
effect-lightning-amplitude = Розмах
effect-lightning-detail = Деталі
effect-lightning-branches = Гілки
effect-lightning-width = Товщина ліній
effect-lightning-glow = Радіус світіння
effect-lightning-core = Колір середини
effect-lightning-color = Колір світіння
effect-lightning-evolution = Розвиток
effect-lightning-seed = Випадкове число
effect-lightning-blend = Малювати
effect-lightning-blend-over = Поверх шару
effect-lightning-blend-inside = Лише на шарі
effect-lightning-blend-alone = Без шару
effect-lightning-amount = Величина

effect-mask_stroke = Обведення маски
effect-mask_stroke-mask = Маска
effect-mask_stroke-in_turn = Маски по черзі
effect-mask_stroke-color = Колір
effect-mask_stroke-width = Товщина
effect-mask_stroke-softness = М’якість
effect-mask_stroke-spacing = Крок мазків
effect-mask_stroke-start = Початок
effect-mask_stroke-end = Кінець
effect-mask_stroke-blend = Малювати
effect-mask_stroke-blend-over = Поверх шару
effect-mask_stroke-blend-inside = Лише на шарі
effect-mask_stroke-blend-alone = Без шару
effect-mask_stroke-blend-reveal = Проявляє шар
effect-mask_stroke-amount = Величина

# Sound as a picture: how strong each pitch is, and the wave.
effect-sound_spectrum = Спектр звуку
effect-sound_spectrum-sound = Звук шару
effect-sound_spectrum-channel = Канал
effect-sound_spectrum-channel-both = Обидва
effect-sound_spectrum-channel-left = Лівий
effect-sound_spectrum-channel-right = Правий
effect-sound_spectrum-start = Початок
effect-sound_spectrum-end = Кінець
effect-sound_spectrum-form = Форма
effect-sound_spectrum-form-line = Лінія
effect-sound_spectrum-form-circle = Коло навколо початку
effect-sound_spectrum-form-mask = Уздовж маски
effect-sound_spectrum-mask = Маска
effect-sound_spectrum-style = Вигляд
effect-sound_spectrum-style-bars = Стовпчики
effect-sound_spectrum-style-line = Лінія
effect-sound_spectrum-style-dots = Точки
effect-sound_spectrum-side = Бік
effect-sound_spectrum-side-both = Обидва
effect-sound_spectrum-side-above = Зверху
effect-sound_spectrum-side-below = Знизу
effect-sound_spectrum-bars = Кількість стовпчиків
effect-sound_spectrum-low = Нижня частота, Гц
effect-sound_spectrum-high = Верхня частота, Гц
effect-sound_spectrum-scale = Розподілити частоти
effect-sound_spectrum-scale-octaves = За октавами
effect-sound_spectrum-scale-hertz = Рівномірно за герцами
effect-sound_spectrum-range = Найтихіше, дБ нижче повного
effect-sound_spectrum-window = Усереднювати за, мс
effect-sound_spectrum-height = Висота
effect-sound_spectrum-thickness = Товщина
effect-sound_spectrum-softness = М’якість
effect-sound_spectrum-color = Колір
effect-sound_spectrum-blend = Малювати
effect-sound_spectrum-blend-over = Поверх шару
effect-sound_spectrum-blend-inside = Лише на шарі
effect-sound_spectrum-blend-alone = Без шару
effect-sound_spectrum-amount = Величина
effect-sound_spectrum-color_end = Колір на повній висоті

effect-sound_wave = Хвиля звуку
effect-sound_wave-sound = Звук шару
effect-sound_wave-channel = Канал
effect-sound_wave-channel-both = Обидва
effect-sound_wave-channel-left = Лівий
effect-sound_wave-channel-right = Правий
effect-sound_wave-start = Початок
effect-sound_wave-end = Кінець
effect-sound_wave-form = Форма
effect-sound_wave-form-line = Лінія
effect-sound_wave-form-circle = Коло навколо початку
effect-sound_wave-form-mask = Уздовж маски
effect-sound_wave-mask = Маска
effect-sound_wave-style = Вигляд
effect-sound_wave-style-bars = Стовпчики
effect-sound_wave-style-line = Лінія
effect-sound_wave-style-dots = Точки
effect-sound_wave-points = Кількість точок
effect-sound_wave-window = Показати, мс
effect-sound_wave-height = Висота
effect-sound_wave-thickness = Товщина
effect-sound_wave-softness = М’якість
effect-sound_wave-color = Колір
effect-sound_wave-blend = Малювати
effect-sound_wave-blend-over = Поверх шару
effect-sound_wave-blend-inside = Лише на шарі
effect-sound_wave-blend-alone = Без шару
effect-sound_wave-amount = Величина

effect-color_key = Видалення кольору
effect-color_key-color = Колір
effect-color_key-tolerance = Допуск
effect-color_key-softness = М’якість
effect-color_key-invert = Тільки цей колір
effect-color_key-shift = Зсув краю
effect-color_key-edge_softness = М’якість краю
effect-color_key-sides = Краї не чіпати
effect-color_key-view = Показувати
effect-color_key-view-result = Результат
effect-color_key-view-matte = Що лишається

effect-cryptomatte = Мат з об’єктів
effect-cryptomatte-layer = Шар з об’єктами (немає: цей самий)
effect-cryptomatte-group = Група
effect-cryptomatte-objects = Об’єкти
effect-cryptomatte-invert = Інвертувати
effect-cryptomatte-view = Показувати
effect-cryptomatte-view-result = Результат
effect-cryptomatte-view-matte = Що лишається
effect-cryptomatte-view-colours = Усі об’єкти в кольорі

effect-difference_key = Видалення за різницею
effect-difference_key-map = Порівняти з
effect-difference_key-place = Положення шару
effect-difference_key-place-stretched = Розтягнути на шар
effect-difference_key-place-in_place = На своєму місці
effect-difference_key-tolerance = Допуск
effect-difference_key-softness = М’якість
effect-difference_key-invert = Лишити однакове
effect-difference_key-shift = Зсув краю
effect-difference_key-edge_softness = М’якість краю
effect-difference_key-sides = Краї не чіпати
effect-difference_key-view = Показувати
effect-difference_key-view-result = Результат
effect-difference_key-view-matte = Що лишається

effect-luma_key = Видалення за яскравістю
effect-luma_key-channel = За каналом
effect-luma_key-channel-lightness = Яскравість
effect-luma_key-channel-red = Червоний
effect-luma_key-channel-green = Зелений
effect-luma_key-channel-blue = Синій
effect-luma_key-channel-alpha = Альфа
effect-luma_key-low = Лишити від
effect-luma_key-low_softness = Знизу м’яко
effect-luma_key-high = Лишити до
effect-luma_key-high_softness = Згори м’яко
effect-luma_key-invert = Інвертувати
effect-luma_key-shift = Зсув краю
effect-luma_key-edge_softness = М’якість краю
effect-luma_key-sides = Краї не чіпати
effect-luma_key-view = Показувати
effect-luma_key-view-result = Результат
effect-luma_key-view-matte = Що лишається

effect-range_key = Видалення діапазону кольорів
effect-range_key-hue = Відтінок
effect-range_key-hue_width = Ширина відтінку
effect-range_key-saturation_low = Насич. від
effect-range_key-saturation_high = Насич. до
effect-range_key-brightness_low = Яскрав. від
effect-range_key-brightness_high = Яскрав. до
effect-range_key-softness = М’якість
effect-range_key-invert = Тільки діапазон
effect-range_key-shift = Зсув краю
effect-range_key-edge_softness = М’якість краю
effect-range_key-sides = Краї не чіпати
effect-range_key-view = Показувати
effect-range_key-view-result = Результат
effect-range_key-view-matte = Що лишається

effect-screen_key = Видалення зеленого фону
effect-screen_key-color = Колір фону
effect-screen_key-protect = Берегти інші
effect-screen_key-gain = Сила
effect-screen_key-edge = Ширина краю
effect-screen_key-clip_black = Прозоро до
effect-screen_key-clip_white = Непрозоро від
effect-screen_key-shift = Зсув краю
effect-screen_key-edge_softness = М’якість краю
effect-screen_key-sides = Краї не чіпати
effect-screen_key-view = Показувати
effect-screen_key-view-result = Результат
effect-screen_key-view-matte = Що лишається

effect-spill = Видалення відсвіту фону
effect-spill-color = Колір фону
effect-spill-amount = Величина
effect-spill-protect = Берегти інші
effect-spill-keep_light = Зберігати яскравість
effect-spill-tint = Колір відсвіту

effect-fractal_noise = Фрактальний шум
effect-fractal_noise-kind = Тип
effect-fractal_noise-kind-basic = Звичайний
effect-fractal_noise-kind-turbulent = Турбулентний
effect-fractal_noise-kind-ridged = Гребені
effect-fractal_noise-invert = Інвертувати
effect-fractal_noise-contrast = Контраст
effect-fractal_noise-brightness = Яскравість
effect-fractal_noise-size = Розмір
effect-fractal_noise-stretch = Розтягнення
effect-fractal_noise-rotation = Поворот
effect-fractal_noise-offset = Зсув
effect-fractal_noise-complexity = Складність
effect-fractal_noise-influence = Сила деталей
effect-fractal_noise-detail = Розмір деталей
effect-fractal_noise-evolution = Розвиток
effect-fractal_noise-cycle = Цикл, обертів
effect-fractal_noise-seed = Випадкове число
effect-fractal_noise-amount = Величина

effect-dust_and_scratches = Пил і подряпини
effect-dust_and_scratches-radius = Радіус
effect-dust_and_scratches-threshold = Поріг

effect-grain = Додати зерно
effect-grain-amount = Величина
effect-grain-size = Розмір
effect-grain-color = Кольоровість
effect-grain-shadows = Тіні
effect-grain-midtones = Середні тони
effect-grain-highlights = Світлі тони
effect-grain-moves = Нове в кожному кадрі
effect-grain-seed = Випадкове число

effect-match_grain = Підігнати зерно
effect-match_grain-like = Зерно як у
effect-match_grain-place = Позиція
effect-match_grain-place-stretched = Розтягнути на шар
effect-match_grain-place-in_place = Як у композиції
effect-match_grain-amount = Величина
effect-match_grain-color = Кольоровість
effect-match_grain-moves = Нове в кожному кадрі
effect-match_grain-seed = Випадкове число

effect-median = Медіана
effect-median-radius = Радіус
effect-median-alpha = І прозорість

effect-noise = Шум
effect-noise-amount = Величина
effect-noise-kind = Тип
effect-noise-kind-even = Рівномірний
effect-noise-kind-bell = За Гаусом
effect-noise-color = Кольоровий
effect-noise-moves = Новий у кожному кадрі
effect-noise-seed = Випадкове число

effect-remove_grain = Прибрати зерно
effect-remove_grain-amount = Зерно яскравості
effect-remove_grain-color = Зерно кольору
effect-remove_grain-frames = Дивитися сусідні кадри
effect-remove_grain-view = Показувати
effect-remove_grain-view-result = Результат
effect-remove_grain-view-grain = Що прибрано

effects-no-layer = Немає
effects-no-objects = У файлі немає об’єктів
effects-this-layer = Цей самий шар
effects-all-masks = Усі маски
effects-no-masks = Масок поки немає
effects-mask-gone = Видалена маска
effects-is-on = Увімкнено
effects-off = Вимкнено
effects-names-hint = По одному в рядку

effect-angle_control = Керування: кут
effect-angle_control-angle = Кут

effect-checkbox_control = Керування: прапорець
effect-checkbox_control-checkbox = Прапорець

effect-color_control = Керування: колір
effect-color_control-color = Колір

effect-dropdown_menu_control = Керування: меню
effect-dropdown_menu_control-menu = Меню
effect-dropdown_menu_control-items = Пункти

effect-layer_control = Керування: шар
effect-layer_control-layer = Шар

effect-point_control = Керування: точка
effect-point_control-point = Точка

effect-slider_control = Керування: повзунок
effect-slider_control-slider = Повзунок

effect-channels = Перестановка каналів
effect-channels-red = Червоний із
effect-channels-red-red = Червоного
effect-channels-red-green = Зеленого
effect-channels-red-blue = Синього
effect-channels-red-alpha = Непрозорості
effect-channels-red-lightness = Яскравості
effect-channels-red-other_red = Червоного іншого
effect-channels-red-other_green = Зеленого іншого
effect-channels-red-other_blue = Синього іншого
effect-channels-red-other_alpha = Непрозорості іншого
effect-channels-red-other_lightness = Яскравості іншого
effect-channels-red-full = Повний
effect-channels-red-none = Порожній
effect-channels-green = Зелений із
effect-channels-green-red = Червоного
effect-channels-green-green = Зеленого
effect-channels-green-blue = Синього
effect-channels-green-alpha = Непрозорості
effect-channels-green-lightness = Яскравості
effect-channels-green-other_red = Червоного іншого
effect-channels-green-other_green = Зеленого іншого
effect-channels-green-other_blue = Синього іншого
effect-channels-green-other_alpha = Непрозорості іншого
effect-channels-green-other_lightness = Яскравості іншого
effect-channels-green-full = Повний
effect-channels-green-none = Порожній
effect-channels-blue = Синій із
effect-channels-blue-red = Червоного
effect-channels-blue-green = Зеленого
effect-channels-blue-blue = Синього
effect-channels-blue-alpha = Непрозорості
effect-channels-blue-lightness = Яскравості
effect-channels-blue-other_red = Червоного іншого
effect-channels-blue-other_green = Зеленого іншого
effect-channels-blue-other_blue = Синього іншого
effect-channels-blue-other_alpha = Непрозорості іншого
effect-channels-blue-other_lightness = Яскравості іншого
effect-channels-blue-full = Повний
effect-channels-blue-none = Порожній
effect-channels-alpha = Непрозорість із
effect-channels-alpha-red = Червоного
effect-channels-alpha-green = Зеленого
effect-channels-alpha-blue = Синього
effect-channels-alpha-alpha = Непрозорості
effect-channels-alpha-lightness = Яскравості
effect-channels-alpha-other_red = Червоного іншого
effect-channels-alpha-other_green = Зеленого іншого
effect-channels-alpha-other_blue = Синього іншого
effect-channels-alpha-other_alpha = Непрозорості іншого
effect-channels-alpha-other_lightness = Яскравості іншого
effect-channels-alpha-full = Повний
effect-channels-alpha-none = Порожній
effect-channels-map = Інший шар
effect-channels-place = Положення шару
effect-channels-place-stretched = Розтягнути на шар
effect-channels-place-in_place = На своєму місці

effect-channel_space = Канали у тон і яскравість
effect-channel_space-space = Канали стають
effect-channel_space-space-hsl = Відтінок, насиченість, світлота
effect-channel_space-space-hsv = Відтінок, насиченість, яскравість
effect-channel_space-space-yuv = YUV
effect-channel_space-back = Назад у червоний, зелений, синій

effect-invert = Інверсія
effect-invert-channel = Канал
effect-invert-channel-rgb = Усі кольори
effect-invert-channel-red = Червоний
effect-invert-channel-green = Зелений
effect-invert-channel-blue = Синій
effect-invert-channel-alpha = Непрозорість
effect-invert-channel-lightness = Світлота
effect-invert-amount = Величина

effect-layer_matte = Мат із шару
effect-layer_matte-map = Шар (немає: цей самий)
effect-layer_matte-place = Положення шару
effect-layer_matte-place-stretched = Розтягнути на шар
effect-layer_matte-place-in_place = На своєму місці
effect-layer_matte-channel = За каналом
effect-layer_matte-channel-alpha = Непрозорість
effect-layer_matte-channel-lightness = Яскравість
effect-layer_matte-channel-red = Червоний
effect-layer_matte-channel-green = Зелений
effect-layer_matte-channel-blue = Синій
effect-layer_matte-invert = Навпаки
effect-layer_matte-keep_own = Берегти альфу

effect-unmult = Видалення чорного фону
effect-unmult-black = Чорне до

effect-matte_clean = Чищення мату
effect-matte_clean-clip_black = Прозоро до
effect-matte_clean-clip_white = Непрозоро від
effect-matte_clean-specks = Цятки до
effect-matte_clean-holes = Дірки до
effect-matte_clean-view = Показувати
effect-matte_clean-view-result = Результат
effect-matte_clean-view-matte = Мат

effect-matte_edge = Край мату
effect-matte_edge-shift = Зсув краю
effect-matte_edge-softness = М’якість
effect-matte_edge-second_shift = Потім зсунути ще
effect-matte_edge-sides = Краї не чіпати
effect-matte_edge-view = Показувати
effect-matte_edge-view-result = Результат
effect-matte_edge-view-matte = Мат

effect-matte_steady = Спокійний мат
effect-matte_steady-frames = Кадрів з кожного боку
effect-matte_steady-amount = Величина
effect-matte_steady-limit = Найбільше тремтіння
effect-matte_steady-view = Показувати
effect-matte_steady-view-result = Результат
effect-matte_steady-view-matte = Мат

# Echoes come after the layer, or before it if the seconds are negative.
effect-echo = Відлуння
effect-echo-delay = Інтервал, с
effect-echo-count = Повторів
effect-echo-strength = Сила першого
effect-echo-fade = Спад
effect-echo-mode = Як складати
effect-echo-mode-behind = Позаду шару
effect-echo-mode-in_front = Поверх шару
effect-echo-mode-add = Додавання
effect-echo-mode-screen = Екран
effect-echo-mode-lighter = Що світліше
effect-echo-mode-darker = Що темніше
effect-echo-mode-average = Середнє

# Choppy movement: fewer pictures a second than the composition has.
# For film that was shot with a short exposure, or drawn.
effect-motion_trail = Розмиття в русі за зображенням
effect-motion_trail-shutter = Кут затвора

effect-posterize_time = Уривчастий рух
effect-posterize_time-rate = Кадрів/с

effect-time_displacement = Зміщення в часі
effect-time_displacement-map = Шар-карта (немає: цей самий)
effect-time_displacement-place = Положення карти
effect-time_displacement-place-stretched = Розтягнути на шар
effect-time_displacement-place-in_place = На своєму місці
effect-time_displacement-time = Секунди Ч/Б
effect-time_displacement-steps = Моментів/с
effect-time_displacement-mix = Змішувати
