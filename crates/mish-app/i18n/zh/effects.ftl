# SPDX-License-Identifier: GPL-3.0-only
# Effects: effect-<effect> is its name, effect-<effect>-<parameter> that of a parameter, and
# with -<item> after it that of a choice in a menu.

effects-category-blur = 模糊和锐化
effects-category-channel = 通道
effects-category-color = 颜色
effects-category-control = 表达式控制
effects-category-distort = 扭曲
effects-category-generate = 生成
effects-category-noise = 杂色和颗粒
effects-category-stylize = 风格化
effects-category-transition = 过渡

effects-search = 查找效果和预设
effects-presets = 我的预设
effects-apply = 应用到所选图层
effects-add = 添加效果
effects-on = 效果已启用
effects-reset = 重置
effects-pick-layer = 请选择带有画面的图层以添加效果
effects-none = 没有效果
effects-none-hint = 将效果拖到这里，或用加号添加
effects-no-picture = 此图层没有可更改的画面，但可以添加用于表达式的控制
effects-locked = 图层已锁定
effects-unknown = 此版本的程序没有这个效果。它会原样保留在项目中
effects-preset-title = 保存预设
effects-preset-replaces = 将替换同名的预设
effects-preset-saved = 预设已保存：{ $name }
effects-preset-failed = 无法更改预设：{ $why }
effects-delete-preset = 删除预设
effects-delete-for-good = 永久删除
effects-broken-presets = { $n ->
   *[other] 有 { $n } 个预设文件无法读取
}

curve-add = 添加点
curve-point = 点 { $n }
curve-input = 输入
curve-output = 输出
curve-delete = 删除点
curve-straight = 拉直

table-choose = 选择文件…
table-missing = 找不到 { $file }，效果不起作用
table-unreadable = 无法将 { $file } 作为 LUT 读取，效果不起作用

effect-directional_blur = 方向模糊
effect-directional_blur-direction = 方向
effect-directional_blur-length = 长度

effect-gaussian_blur = 高斯模糊
effect-gaussian_blur-radius = 半径
effect-gaussian_blur-directions = 方向
effect-gaussian_blur-directions-both = 水平和垂直
effect-gaussian_blur-directions-across = 水平
effect-gaussian_blur-directions-down = 垂直
effect-gaussian_blur-keep_shape = 保持轮廓

effect-lens_blur = 镜头模糊
effect-lens_blur-radius = 半径
effect-lens_blur-shape = 光圈形状
effect-lens_blur-shape-circle = 圆形
effect-lens_blur-shape-three = 3 叶片
effect-lens_blur-shape-four = 4 叶片
effect-lens_blur-shape-five = 5 叶片
effect-lens_blur-shape-six = 6 叶片
effect-lens_blur-shape-seven = 7 叶片
effect-lens_blur-shape-eight = 8 叶片
effect-lens_blur-rotation = 旋转
effect-lens_blur-roundness = 圆度
effect-lens_blur-highlights = 高光增益
effect-lens_blur-threshold = 高光阈值
effect-map_blur = 贴图模糊
effect-map_blur-radius = 半径
effect-map_blur-map = 贴图图层
effect-map_blur-place = 贴图位置
effect-map_blur-place-stretched = 拉伸至图层
effect-map_blur-place-in_place = 原位
effect-map_blur-invert = 模糊暗部

effect-sharpen = 锐化
effect-sharpen-amount = 数量
effect-sharpen-radius = 半径
effect-sharpen-threshold = 阈值

effect-spin_blur = 旋转模糊
effect-spin_blur-center = 中心
effect-spin_blur-angle = 角度

effect-zoom_blur = 缩放模糊
effect-zoom_blur-center = 中心
effect-zoom_blur-amount = 数量

effect-color_balance = 色彩平衡
effect-color_balance-shadow_red = 阴影：红色
effect-color_balance-shadow_green = 阴影：绿色
effect-color_balance-shadow_blue = 阴影：蓝色
effect-color_balance-middle_red = 中间调：红色
effect-color_balance-middle_green = 中间调：绿色
effect-color_balance-middle_blue = 中间调：蓝色
effect-color_balance-light_red = 高光：红色
effect-color_balance-light_green = 高光：绿色
effect-color_balance-light_blue = 高光：蓝色
effect-color_balance-keep_light = 保持明度

effect-curves = 曲线
effect-curves-all = 所有颜色
effect-curves-red = 红色
effect-curves-green = 绿色
effect-curves-blue = 蓝色
effect-curves-alpha = Alpha

effect-exposure = 曝光度
effect-exposure-stops = 档数
effect-exposure-offset = 偏移
effect-exposure-gamma = 灰度系数

effect-hue_saturation = 色相/饱和度
effect-hue_saturation-range = 颜色
effect-hue_saturation-range-all = 全部
effect-hue_saturation-range-reds = 红色
effect-hue_saturation-range-yellows = 黄色
effect-hue_saturation-range-greens = 绿色
effect-hue_saturation-range-cyans = 青色
effect-hue_saturation-range-blues = 蓝色
effect-hue_saturation-range-magentas = 洋红
effect-hue_saturation-hue = 色相
effect-hue_saturation-saturation = 饱和度
effect-hue_saturation-lightness = 明度
effect-hue_saturation-colorize = 着色

effect-levels = 色阶
effect-levels-channel = 通道
effect-levels-channel-all = 所有颜色
effect-levels-channel-red = 红色
effect-levels-channel-green = 绿色
effect-levels-channel-blue = 蓝色
effect-levels-channel-alpha = Alpha
effect-levels-black = 输入黑色
effect-levels-white = 输入白色
effect-levels-gamma = 灰度系数
effect-levels-out_black = 输出黑色
effect-levels-out_white = 输出白色
effect-levels-clip_black = 剪切黑色
effect-levels-clip_white = 剪切白色

effect-lut = 应用 LUT
effect-lut-file = 文件
effect-lut-amount = 数量

effect-photo_filter = 照片滤镜
effect-photo_filter-color = 颜色
effect-photo_filter-density = 密度
effect-photo_filter-keep_light = 保持明度

effect-tint = 色调
effect-tint-black = 将黑色映射到
effect-tint-white = 将白色映射到
effect-tint-amount = 数量

effect-tritone = 三色调
effect-tritone-shadows = 阴影
effect-tritone-middle = 中间调
effect-tritone-highlights = 高光
effect-tritone-amount = 数量

effect-fill = 填充
effect-fill-color = 颜色
effect-fill-amount = 数量

effect-four_colors = 四色渐变
effect-four_colors-point_1 = 点 1
effect-four_colors-color_1 = 颜色 1
effect-four_colors-point_2 = 点 2
effect-four_colors-color_2 = 颜色 2
effect-four_colors-point_3 = 点 3
effect-four_colors-color_3 = 颜色 3
effect-four_colors-point_4 = 点 4
effect-four_colors-color_4 = 颜色 4
effect-four_colors-softness = 柔和度
effect-four_colors-scatter = 散布
effect-four_colors-amount = 数量

effect-gradient = 渐变
effect-gradient-start = 开始
effect-gradient-start_color = 起始颜色
effect-gradient-end = 结束
effect-gradient-end_color = 结束颜色
effect-gradient-shape = 形状
effect-gradient-shape-linear = 线性渐变
effect-gradient-shape-radial = 径向渐变
effect-gradient-scatter = 散布
effect-gradient-amount = 数量

effect-drop_shadow = 投影
effect-drop_shadow-color = 颜色
effect-drop_shadow-opacity = 不透明度
effect-drop_shadow-direction = 方向
effect-drop_shadow-distance = 距离
effect-drop_shadow-softness = 柔和度
effect-drop_shadow-only = 仅阴影

effect-glow = 发光
effect-glow-threshold = 阈值
effect-glow-radius = 半径
effect-glow-intensity = 强度
effect-glow-colors = 颜色来源
effect-glow-colors-own = 图层自身
effect-glow-colors-chosen = 自选
effect-glow-color = 颜色
effect-glow-mode = 模式
effect-glow-mode-add = 相加
effect-glow-mode-screen = 屏幕
effect-glow-only = 仅发光

effect-mirror = 镜像
effect-mirror-center = 中心
effect-mirror-angle = 角度

effect-offset = 偏移
effect-offset-center = 中心移至
effect-offset-original = 与原图混合

effect-gradient_wipe = 渐变擦除
effect-gradient_wipe-completion = 完成度
effect-gradient_wipe-softness = 柔和度
effect-gradient_wipe-invert = 先亮部
effect-gradient_wipe-map = 贴图图层
effect-gradient_wipe-place = 贴图位置
effect-gradient_wipe-place-stretched = 拉伸至图层
effect-gradient_wipe-place-in_place = 原位

effect-linear_wipe = 线性擦除
effect-linear_wipe-completion = 完成度
effect-linear_wipe-angle = 方向
effect-linear_wipe-feather = 羽化

effect-radial_wipe = 径向擦除
effect-radial_wipe-completion = 完成度
effect-radial_wipe-start = 起始角度
effect-radial_wipe-center = 中心
effect-radial_wipe-way = 旋转方向
effect-radial_wipe-way-clockwise = 顺时针
effect-radial_wipe-way-counterclockwise = 逆时针
effect-radial_wipe-way-both = 双向
effect-radial_wipe-feather = 羽化

effect-motion_tile = 平铺
effect-motion_tile-center = 图块中心
effect-motion_tile-tile_width = 图块宽度
effect-motion_tile-tile_height = 图块高度
effect-motion_tile-output_width = 输出宽度
effect-motion_tile-output_height = 输出高度
effect-motion_tile-mirror = 镜像边缘
effect-motion_tile-phase = 相位
effect-motion_tile-rows = 错开行

effect-transform = 变换
effect-transform-anchor = 锚点
effect-transform-position = 位置
effect-transform-uniform = 等比缩放
effect-transform-scale = 缩放
effect-transform-scale_width = 缩放宽度
effect-transform-skew = 倾斜
effect-transform-skew_axis = 倾斜轴
effect-transform-rotation = 旋转
effect-transform-opacity = 不透明度

effect-bulge = 凸出
effect-bulge-center = 中心
effect-bulge-horizontal = 水平半径
effect-bulge-vertical = 垂直半径
effect-bulge-amount = 数量

effect-corner_pin = 边角定位
effect-corner_pin-upper_left = 左上
effect-corner_pin-upper_right = 右上
effect-corner_pin-lower_left = 左下
effect-corner_pin-lower_right = 右下

effect-displacement_map = 置换图
effect-displacement_map-map = 贴图图层
effect-displacement_map-place = 贴图位置
effect-displacement_map-place-stretched = 拉伸至图层
effect-displacement_map-place-in_place = 原位
effect-displacement_map-horizontal_by = 水平依据
effect-displacement_map-horizontal_by-red = 红色
effect-displacement_map-horizontal_by-green = 绿色
effect-displacement_map-horizontal_by-blue = 蓝色
effect-displacement_map-horizontal_by-alpha = Alpha
effect-displacement_map-horizontal_by-luminance = 亮度
effect-displacement_map-horizontal_by-lightness = 明度
effect-displacement_map-horizontal_by-saturation = 饱和度
effect-displacement_map-horizontal_by-hue = 色相
effect-displacement_map-horizontal_by-off = 关
effect-displacement_map-horizontal = 最大水平量
effect-displacement_map-vertical_by = 垂直依据
effect-displacement_map-vertical_by-red = 红色
effect-displacement_map-vertical_by-green = 绿色
effect-displacement_map-vertical_by-blue = 蓝色
effect-displacement_map-vertical_by-alpha = Alpha
effect-displacement_map-vertical_by-luminance = 亮度
effect-displacement_map-vertical_by-lightness = 明度
effect-displacement_map-vertical_by-saturation = 饱和度
effect-displacement_map-vertical_by-hue = 色相
effect-displacement_map-vertical_by-off = 关
effect-displacement_map-vertical = 最大垂直量
effect-displacement_map-wrap = 环绕边缘

effect-lens_distortion = 镜头畸变
effect-lens_distortion-field_of_view = 视场角
effect-lens_distortion-reverse = 拉直
effect-lens_distortion-along = 测量方向
effect-lens_distortion-along-width = 宽度
effect-lens_distortion-along-height = 高度
effect-lens_distortion-along-diagonal = 对角线
effect-lens_distortion-center = 中心

effect-magnify = 放大镜
effect-magnify-center = 中心
effect-magnify-magnification = 放大率
effect-magnify-size = 大小
effect-magnify-shape = 形状
effect-magnify-shape-circle = 圆形
effect-magnify-shape-square = 正方形
effect-magnify-feather = 羽化
effect-magnify-opacity = 不透明度

effect-polar = 极坐标
effect-polar-kind = 转换
effect-polar-kind-to_disc = 图层变圆盘
effect-polar-kind-to_flat = 圆盘变图层
effect-polar-amount = 数量

effect-ripple = 水波
effect-ripple-center = 中心
effect-ripple-radius = 半径
effect-ripple-kind = 类型
effect-ripple-kind-straight = 直线
effect-ripple-kind-round = 带旋涡
effect-ripple-width = 波宽
effect-ripple-height = 波高
effect-ripple-phase = 相位

effect-spherize = 球面化
effect-spherize-center = 中心
effect-spherize-radius = 半径
effect-spherize-amount = 数量

effect-turbulent_displace = 湍流置换
effect-turbulent_displace-kind = 类型
effect-turbulent_displace-kind-turbulent = 湍流
effect-turbulent_displace-kind-twist = 扭转
effect-turbulent_displace-kind-bulge = 凸出
effect-turbulent_displace-kind-horizontal = 水平
effect-turbulent_displace-kind-vertical = 垂直
effect-turbulent_displace-amount = 数量
effect-turbulent_displace-size = 大小
effect-turbulent_displace-offset = 偏移
effect-turbulent_displace-complexity = 复杂度
effect-turbulent_displace-evolution = 演化
effect-turbulent_displace-seed = 随机种子
effect-turbulent_displace-pin = 固定的边缘
effect-turbulent_displace-pin-none = 无
effect-turbulent_displace-pin-all = 全部
effect-turbulent_displace-pin-sides = 左右
effect-turbulent_displace-pin-top_bottom = 上下
effect-turbulent_displace-pin-left = 左
effect-turbulent_displace-pin-top = 上
effect-turbulent_displace-pin-right = 右
effect-turbulent_displace-pin-bottom = 下

effect-twirl = 旋转扭曲
effect-twirl-center = 中心
effect-twirl-radius = 半径
effect-twirl-angle = 角度

effect-wave = 波浪
effect-wave-kind = 类型
effect-wave-kind-sine = 正弦
effect-wave-kind-triangle = 三角形
effect-wave-kind-square = 方波
effect-wave-kind-sawtooth = 锯齿
effect-wave-kind-circles = 半圆
effect-wave-kind-noise = 随机
effect-wave-height = 波高
effect-wave-width = 波宽
effect-wave-direction = 方向
effect-wave-phase = 相位
effect-wave-pin = 固定的边缘
effect-wave-pin-none = 无
effect-wave-pin-all = 全部
effect-wave-pin-sides = 左右
effect-wave-pin-top_bottom = 上下
effect-wave-pin-left = 左
effect-wave-pin-top = 上
effect-wave-pin-right = 右
effect-wave-pin-bottom = 下

effect-beam = 光束
effect-beam-start = 开始
effect-beam-end = 结束
effect-beam-length = 长度
effect-beam-time = 时间
effect-beam-start_width = 起点宽度
effect-beam-end_width = 终点宽度
effect-beam-softness = 柔和度
effect-beam-inside = 内部颜色
effect-beam-outside = 边缘颜色
effect-beam-blend = 绘制方式
effect-beam-blend-over = 在图层上方
effect-beam-blend-inside = 仅在图层范围内
effect-beam-blend-alone = 不含图层
effect-beam-amount = 数量

effect-cells = 细胞
effect-cells-kind = 类型
effect-cells-kind-bubbles = 气泡
effect-cells-kind-borders = 边界
effect-cells-kind-plates = 板块
effect-cells-size = 大小
effect-cells-offset = 偏移
effect-cells-disorder = 无序度
effect-cells-contrast = 对比度
effect-cells-invert = 反转
effect-cells-evolution = 演化
effect-cells-seed = 随机种子
effect-cells-dark = 深色
effect-cells-bright = 浅色
effect-cells-blend = 绘制方式
effect-cells-blend-over = 在图层上方
effect-cells-blend-inside = 仅在图层范围内
effect-cells-blend-alone = 不含图层
effect-cells-amount = 数量

effect-checkerboard = 棋盘格
effect-checkerboard-anchor = 锚点
effect-checkerboard-width = 单元格宽度
effect-checkerboard-height = 单元格高度
effect-checkerboard-color = 颜色
effect-checkerboard-blend = 绘制方式
effect-checkerboard-blend-over = 在图层上方
effect-checkerboard-blend-inside = 仅在图层范围内
effect-checkerboard-blend-alone = 不含图层
effect-checkerboard-amount = 数量

effect-ellipse = 椭圆
effect-ellipse-center = 中心
effect-ellipse-width = 宽度
effect-ellipse-height = 高度
effect-ellipse-thickness = 圆环粗细
effect-ellipse-feather = 羽化
effect-ellipse-invert = 反转
effect-ellipse-color = 颜色
effect-ellipse-blend = 绘制方式
effect-ellipse-blend-over = 在图层上方
effect-ellipse-blend-inside = 仅在图层范围内
effect-ellipse-blend-alone = 不含图层
effect-ellipse-amount = 数量

effect-grid = 网格
effect-grid-anchor = 锚点
effect-grid-width = 单元格宽度
effect-grid-height = 单元格高度
effect-grid-border = 线条粗细
effect-grid-color = 颜色
effect-grid-blend = 绘制方式
effect-grid-blend-over = 在图层上方
effect-grid-blend-inside = 仅在图层范围内
effect-grid-blend-alone = 不含图层
effect-grid-amount = 数量

effect-lens_flare = 镜头光晕
effect-lens_flare-light = 光源
effect-lens_flare-size = 大小
effect-lens_flare-brightness = 亮度
effect-lens_flare-color = 颜色
effect-lens_flare-rays = 光线
effect-lens_flare-turn = 光线旋转
effect-lens_flare-ghosts = 反射
effect-lens_flare-blend = 模式
effect-lens_flare-blend-add = 相加
effect-lens_flare-blend-screen = 屏幕
effect-lens_flare-blend-alone = 不含图层

effect-lightning = 闪电
effect-lightning-start = 开始
effect-lightning-end = 结束
effect-lightning-amplitude = 幅度
effect-lightning-detail = 细节
effect-lightning-branches = 分支
effect-lightning-width = 线条粗细
effect-lightning-glow = 发光半径
effect-lightning-core = 核心颜色
effect-lightning-color = 发光颜色
effect-lightning-evolution = 演化
effect-lightning-seed = 随机种子
effect-lightning-blend = 绘制方式
effect-lightning-blend-over = 在图层上方
effect-lightning-blend-inside = 仅在图层范围内
effect-lightning-blend-alone = 不含图层
effect-lightning-amount = 数量

effect-mask_stroke = 蒙版描边
effect-mask_stroke-mask = 蒙版
effect-mask_stroke-in_turn = 逐个蒙版
effect-mask_stroke-color = 颜色
effect-mask_stroke-width = 宽度
effect-mask_stroke-softness = 柔和度
effect-mask_stroke-spacing = 笔触间距
effect-mask_stroke-start = 开始
effect-mask_stroke-end = 结束
effect-mask_stroke-blend = 绘制方式
effect-mask_stroke-blend-over = 在图层上方
effect-mask_stroke-blend-inside = 仅在图层范围内
effect-mask_stroke-blend-alone = 不含图层
effect-mask_stroke-blend-reveal = 显露图层
effect-mask_stroke-amount = 数量

effect-fractal_noise = 分形杂色
effect-fractal_noise-kind = 类型
effect-fractal_noise-kind-basic = 基本
effect-fractal_noise-kind-turbulent = 湍流
effect-fractal_noise-kind-ridged = 山脊
effect-fractal_noise-invert = 反转
effect-fractal_noise-contrast = 对比度
effect-fractal_noise-brightness = 亮度
effect-fractal_noise-size = 大小
effect-fractal_noise-stretch = 拉伸
effect-fractal_noise-rotation = 旋转
effect-fractal_noise-offset = 偏移
effect-fractal_noise-complexity = 复杂度
effect-fractal_noise-influence = 细节强度
effect-fractal_noise-detail = 细节大小
effect-fractal_noise-evolution = 演化
effect-fractal_noise-cycle = 循环（圈数）
effect-fractal_noise-seed = 随机种子
effect-fractal_noise-amount = 数量

effects-no-layer = 无
effects-this-layer = 此图层
effects-all-masks = 所有蒙版
effects-no-masks = 还没有蒙版
effects-mask-gone = 已删除的蒙版
effects-is-on = 开
effects-off = 关
effects-names-hint = 每行一个

effect-angle_control = 角度控制
effect-angle_control-angle = 角度

effect-checkbox_control = 复选框控制
effect-checkbox_control-checkbox = 复选框

effect-color_control = 颜色控制
effect-color_control-color = 颜色

effect-dropdown_menu_control = 菜单控制
effect-dropdown_menu_control-menu = 菜单
effect-dropdown_menu_control-items = 项目

effect-layer_control = 图层控制
effect-layer_control-layer = 图层

effect-point_control = 点控制
effect-point_control-point = 点

effect-slider_control = 滑块控制
effect-slider_control-slider = 滑块
