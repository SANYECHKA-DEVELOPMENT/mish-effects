# SPDX-License-Identifier: GPL-3.0-only
# Effects: effect-<effect> is its name, effect-<effect>-<parameter> that of a parameter, and
# with -<item> after it that of a choice in a menu.

effects-category-blur = 模糊和锐化
effects-category-channel = 通道
effects-category-color = 颜色
effects-category-control = 表达式控制
effects-category-distort = 扭曲
effects-category-generate = 生成
effects-category-key = 抠像
effects-category-noise = 杂色和颗粒
effects-category-stylize = 风格化
effects-category-time = 时间
effects-category-transition = 过渡

effects-search = 查找效果和预设
effects-presets = 我的预设
effects-apply = 应用到所选图层
effects-add = 添加效果
effects-on = 效果已启用
pick-color = 从画面中取色
pick-objects = 在画面中选择对象
effects-reset = 重置
effects-pick-layer = 请选择带有画面的图层以添加效果
effects-none = 没有效果
effects-none-hint = 将效果拖到这里，或用加号添加
effects-no-picture = 此图层没有可更改的画面，但可以添加用于表达式的控制
effects-only-sound = 此图层只有声音。要看到它，请从“生成”中添加“声音频谱”或“声音波形”，也可以添加用于表达式的控制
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

effect-box_blur = 方框模糊
effect-box_blur-radius = 半径
effect-box_blur-iterations = 重复次数
effect-box_blur-directions = 方向
effect-box_blur-directions-both = 水平和垂直
effect-box_blur-directions-across = 水平
effect-box_blur-directions-down = 垂直
effect-box_blur-keep_shape = 保持轮廓

effect-channel_blur = 通道模糊
effect-channel_blur-red = 红色半径
effect-channel_blur-green = 绿色半径
effect-channel_blur-blue = 蓝色半径
effect-channel_blur-alpha = 不透明度半径
effect-channel_blur-directions = 方向
effect-channel_blur-directions-both = 水平和垂直
effect-channel_blur-directions-across = 水平
effect-channel_blur-directions-down = 垂直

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
effect-lens_blur-map = 深度图
effect-lens_blur-place = 贴图位置
effect-lens_blur-place-stretched = 拉伸至图层
effect-lens_blur-place-in_place = 原位
effect-lens_blur-focus = 对焦深度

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

effect-surface_blur = 保留边缘的模糊
effect-surface_blur-radius = 半径
effect-surface_blur-threshold = 阈值
effect-surface_blur-view = 显示
effect-surface_blur-view-picture = 画面
effect-surface_blur-view-edges = 边缘
effect-surface_blur-view-both = 画面叠加边缘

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

effect-bend = 弯曲
effect-bend-kind = 形状
effect-bend-kind-arc = 弧形
effect-bend-kind-arc_lower = 下边缘
effect-bend-kind-arc_upper = 上边缘
effect-bend-kind-arch = 拱形
effect-bend-kind-bulge = 桶形
effect-bend-kind-flag = 旗形
effect-bend-kind-wave = 内部波浪
effect-bend-kind-fish = 鱼形
effect-bend-kind-rise = 上升
effect-bend-kind-inflate = 膨胀
effect-bend-kind-squeeze = 挤压
effect-bend-kind-shell_lower = 贝壳，下边缘
effect-bend-kind-shell_upper = 贝壳，上边缘
effect-bend-axis = 弯曲方向
effect-bend-axis-across = 沿宽度
effect-bend-axis-down = 沿高度
effect-bend-bend = 弯曲程度
effect-bend-horizontal = 向侧面倾斜
effect-bend-vertical = 向后倾斜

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

effect-enlarge = 保留细节放大
effect-enlarge-center = 中心
effect-enlarge-scale = 缩放
effect-enlarge-detail = 细节
effect-enlarge-noise = 去除噪点

effect-reshape = 轮廓变形
effect-reshape-first = 第一个轮廓
effect-reshape-second = 第二个轮廓
effect-reshape-limit = 边界
effect-reshape-amount = 数量
effect-reshape-shift = 沿轮廓偏移

effect-smear = 涂抹
effect-smear-part = 部分
effect-smear-way = 路径
effect-smear-amount = 数量
effect-smear-reach = 范围
effect-smear-turn = 旋转
effect-smear-size = 结束时大小

effect-magnify = 放大镜
effect-magnify-center = 中心
effect-magnify-magnification = 放大率
effect-magnify-size = 大小
effect-magnify-link = 随放大率增大
effect-magnify-link-none = 无
effect-magnify-link-size = 大小
effect-magnify-link-size_and_feather = 大小和羽化
effect-magnify-shape = 形状
effect-magnify-shape-circle = 圆形
effect-magnify-shape-square = 正方形
effect-magnify-feather = 羽化
effect-magnify-opacity = 不透明度
effect-magnify-blend = 混合模式
effect-magnify-blend-normal = 正常
effect-magnify-blend-darken = 变暗
effect-magnify-blend-multiply = 相乘
effect-magnify-blend-color_burn = 颜色加深
effect-magnify-blend-linear_burn = 线性加深
effect-magnify-blend-darker_color = 较深的颜色
effect-magnify-blend-add = 相加
effect-magnify-blend-lighten = 变亮
effect-magnify-blend-screen = 屏幕
effect-magnify-blend-color_dodge = 颜色减淡
effect-magnify-blend-lighter_color = 较浅的颜色
effect-magnify-blend-overlay = 叠加
effect-magnify-blend-soft_light = 柔光
effect-magnify-blend-hard_light = 强光
effect-magnify-blend-linear_light = 线性光
effect-magnify-blend-vivid_light = 亮光
effect-magnify-blend-pin_light = 点光
effect-magnify-blend-hard_mix = 纯色混合
effect-magnify-blend-difference = 差值
effect-magnify-blend-exclusion = 排除
effect-magnify-blend-subtract = 相减
effect-magnify-blend-divide = 相除
effect-magnify-blend-hue = 色相
effect-magnify-blend-saturation = 饱和度
effect-magnify-blend-color = 颜色
effect-magnify-blend-luminosity = 发光度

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

# For film from a camera that takes a picture row by row: what moves leans over.
effect-rolling_shutter = 果冻效应校正
effect-rolling_shutter-rate = 从首行到末行的时间
effect-rolling_shutter-scan = 末行位于
effect-rolling_shutter-scan-down = 底部
effect-rolling_shutter-scan-up = 顶部
effect-rolling_shutter-scan-right = 右侧
effect-rolling_shutter-scan-left = 左侧
effect-rolling_shutter-method = 校正依据
effect-rolling_shutter-method-camera = 摄像机运动
effect-rolling_shutter-method-pixels = 每个像素的运动
effect-rolling_shutter-fill = 填充边缘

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

# Sound as a picture: how strong each pitch is, and the wave.
effect-sound_spectrum = 声音频谱
effect-sound_spectrum-sound = 声音图层
effect-sound_spectrum-channel = 声道
effect-sound_spectrum-channel-both = 双声道
effect-sound_spectrum-channel-left = 左声道
effect-sound_spectrum-channel-right = 右声道
effect-sound_spectrum-start = 开始
effect-sound_spectrum-end = 结束
effect-sound_spectrum-form = 形状
effect-sound_spectrum-form-line = 直线
effect-sound_spectrum-form-circle = 以开始点为圆心的圆
effect-sound_spectrum-form-mask = 沿蒙版
effect-sound_spectrum-mask = 蒙版
effect-sound_spectrum-style = 样式
effect-sound_spectrum-style-bars = 柱形
effect-sound_spectrum-style-line = 线条
effect-sound_spectrum-style-dots = 圆点
effect-sound_spectrum-side = 绘制侧
effect-sound_spectrum-side-both = 两侧
effect-sound_spectrum-side-above = 上方
effect-sound_spectrum-side-below = 下方
effect-sound_spectrum-bars = 柱数
effect-sound_spectrum-low = 最低频率，Hz
effect-sound_spectrum-high = 最高频率，Hz
effect-sound_spectrum-scale = 频率分布
effect-sound_spectrum-scale-octaves = 按八度
effect-sound_spectrum-scale-hertz = 按赫兹均匀
effect-sound_spectrum-range = 最低电平，低于满幅的 dB
effect-sound_spectrum-window = 平均时长，毫秒
effect-sound_spectrum-height = 高度
effect-sound_spectrum-thickness = 粗细
effect-sound_spectrum-softness = 柔和度
effect-sound_spectrum-color = 颜色
effect-sound_spectrum-blend = 绘制方式
effect-sound_spectrum-blend-over = 在图层上方
effect-sound_spectrum-blend-inside = 仅在图层范围内
effect-sound_spectrum-blend-alone = 不含图层
effect-sound_spectrum-amount = 数量
effect-sound_spectrum-color_end = 满高度时的颜色

effect-sound_wave = 声音波形
effect-sound_wave-sound = 声音图层
effect-sound_wave-channel = 声道
effect-sound_wave-channel-both = 双声道
effect-sound_wave-channel-left = 左声道
effect-sound_wave-channel-right = 右声道
effect-sound_wave-start = 开始
effect-sound_wave-end = 结束
effect-sound_wave-form = 形状
effect-sound_wave-form-line = 直线
effect-sound_wave-form-circle = 以开始点为圆心的圆
effect-sound_wave-form-mask = 沿蒙版
effect-sound_wave-mask = 蒙版
effect-sound_wave-style = 样式
effect-sound_wave-style-bars = 柱形
effect-sound_wave-style-line = 线条
effect-sound_wave-style-dots = 圆点
effect-sound_wave-points = 点数
effect-sound_wave-window = 显示时长，毫秒
effect-sound_wave-height = 高度
effect-sound_wave-thickness = 粗细
effect-sound_wave-softness = 柔和度
effect-sound_wave-color = 颜色
effect-sound_wave-blend = 绘制方式
effect-sound_wave-blend-over = 在图层上方
effect-sound_wave-blend-inside = 仅在图层范围内
effect-sound_wave-blend-alone = 不含图层
effect-sound_wave-amount = 数量

effect-color_key = 颜色抠像
effect-color_key-color = 颜色
effect-color_key-tolerance = 容差
effect-color_key-softness = 柔和度
effect-color_key-invert = 仅保留此颜色
effect-color_key-shift = 移动边缘
effect-color_key-edge_softness = 边缘柔和度
effect-color_key-sides = 不动图层边界
effect-color_key-view = 显示
effect-color_key-view-result = 结果
effect-color_key-view-matte = 保留的部分

effect-cryptomatte = 由对象生成遮罩
effect-cryptomatte-layer = 含对象的图层（无：自身）
effect-cryptomatte-group = 组
effect-cryptomatte-objects = 对象
effect-cryptomatte-invert = 反转
effect-cryptomatte-view = 显示
effect-cryptomatte-view-result = 结果
effect-cryptomatte-view-matte = 保留的部分
effect-cryptomatte-view-colours = 以颜色显示所有对象

effect-difference_key = 差异抠像
effect-difference_key-map = 对比图层
effect-difference_key-place = 图层位置
effect-difference_key-place-stretched = 拉伸至图层
effect-difference_key-place-in_place = 原位
effect-difference_key-tolerance = 容差
effect-difference_key-softness = 柔和度
effect-difference_key-invert = 保留相同部分
effect-difference_key-shift = 移动边缘
effect-difference_key-edge_softness = 边缘柔和度
effect-difference_key-sides = 不动图层边界
effect-difference_key-view = 显示
effect-difference_key-view-result = 结果
effect-difference_key-view-matte = 保留的部分

effect-luma_key = 亮度抠像
effect-luma_key-channel = 依据
effect-luma_key-channel-lightness = 亮度
effect-luma_key-channel-red = 红色
effect-luma_key-channel-green = 绿色
effect-luma_key-channel-blue = 蓝色
effect-luma_key-low = 保留下限
effect-luma_key-low_softness = 下限柔和度
effect-luma_key-high = 保留上限
effect-luma_key-high_softness = 上限柔和度
effect-luma_key-invert = 反转
effect-luma_key-shift = 移动边缘
effect-luma_key-edge_softness = 边缘柔和度
effect-luma_key-sides = 不动图层边界
effect-luma_key-view = 显示
effect-luma_key-view-result = 结果
effect-luma_key-view-matte = 保留的部分

effect-range_key = 颜色范围抠像
effect-range_key-hue = 色相
effect-range_key-hue_width = 色相范围
effect-range_key-saturation_low = 饱和度下限
effect-range_key-saturation_high = 饱和度上限
effect-range_key-brightness_low = 亮度下限
effect-range_key-brightness_high = 亮度上限
effect-range_key-softness = 柔和度
effect-range_key-invert = 仅保留此范围
effect-range_key-shift = 移动边缘
effect-range_key-edge_softness = 边缘柔和度
effect-range_key-sides = 不动图层边界
effect-range_key-view = 显示
effect-range_key-view-result = 结果
effect-range_key-view-matte = 保留的部分

effect-screen_key = 绿幕抠像
effect-screen_key-color = 幕布颜色
effect-screen_key-protect = 保护其他颜色
effect-screen_key-gain = 力度
effect-screen_key-edge = 边缘宽度
effect-screen_key-clip_black = 透明上限
effect-screen_key-clip_white = 不透明下限
effect-screen_key-shift = 移动边缘
effect-screen_key-edge_softness = 边缘柔和度
effect-screen_key-sides = 不动图层边界
effect-screen_key-view = 显示
effect-screen_key-view-result = 结果
effect-screen_key-view-matte = 保留的部分

effect-spill = 去除溢色
effect-spill-color = 幕布颜色
effect-spill-amount = 数量
effect-spill-protect = 保护其他颜色
effect-spill-keep_light = 保持明度
effect-spill-tint = 光的颜色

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

effect-dust_and_scratches = 灰尘和划痕
effect-dust_and_scratches-radius = 半径
effect-dust_and_scratches-threshold = 阈值

effect-grain = 添加颗粒
effect-grain-amount = 数量
effect-grain-size = 大小
effect-grain-color = 颜色
effect-grain-shadows = 阴影
effect-grain-midtones = 中间调
effect-grain-highlights = 高光
effect-grain-moves = 每帧不同
effect-grain-seed = 随机种子

effect-match_grain = 匹配颗粒
effect-match_grain-like = 参照图层
effect-match_grain-place = 位置
effect-match_grain-place-stretched = 拉伸至图层
effect-match_grain-place-in_place = 与合成中一致
effect-match_grain-amount = 数量
effect-match_grain-color = 颜色
effect-match_grain-moves = 每帧不同
effect-match_grain-seed = 随机种子

effect-median = 中值
effect-median-radius = 半径
effect-median-alpha = Alpha 也处理

effect-noise = 杂色
effect-noise-amount = 数量
effect-noise-kind = 类型
effect-noise-kind-even = 均匀
effect-noise-kind-bell = 高斯
effect-noise-color = 彩色
effect-noise-moves = 每帧不同
effect-noise-seed = 随机种子

effect-remove_grain = 去除颗粒
effect-remove_grain-amount = 亮度颗粒
effect-remove_grain-color = 颜色颗粒
effect-remove_grain-frames = 使用相邻帧
effect-remove_grain-view = 显示
effect-remove_grain-view-result = 结果
effect-remove_grain-view-grain = 去除的部分

effects-no-layer = 无
effects-no-objects = 文件中没有对象
effects-this-layer = 此图层
effects-all-masks = 所有蒙版
effects-no-mask = 无蒙版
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

effect-channels = 交换通道
effect-channels-red = 红色来源
effect-channels-red-red = 红色
effect-channels-red-green = 绿色
effect-channels-red-blue = 蓝色
effect-channels-red-alpha = 不透明度
effect-channels-red-lightness = 亮度
effect-channels-red-other_red = 另一图层的红色
effect-channels-red-other_green = 另一图层的绿色
effect-channels-red-other_blue = 另一图层的蓝色
effect-channels-red-other_alpha = 另一图层的不透明度
effect-channels-red-other_lightness = 另一图层的亮度
effect-channels-red-full = 全满
effect-channels-red-none = 全空
effect-channels-green = 绿色来源
effect-channels-green-red = 红色
effect-channels-green-green = 绿色
effect-channels-green-blue = 蓝色
effect-channels-green-alpha = 不透明度
effect-channels-green-lightness = 亮度
effect-channels-green-other_red = 另一图层的红色
effect-channels-green-other_green = 另一图层的绿色
effect-channels-green-other_blue = 另一图层的蓝色
effect-channels-green-other_alpha = 另一图层的不透明度
effect-channels-green-other_lightness = 另一图层的亮度
effect-channels-green-full = 全满
effect-channels-green-none = 全空
effect-channels-blue = 蓝色来源
effect-channels-blue-red = 红色
effect-channels-blue-green = 绿色
effect-channels-blue-blue = 蓝色
effect-channels-blue-alpha = 不透明度
effect-channels-blue-lightness = 亮度
effect-channels-blue-other_red = 另一图层的红色
effect-channels-blue-other_green = 另一图层的绿色
effect-channels-blue-other_blue = 另一图层的蓝色
effect-channels-blue-other_alpha = 另一图层的不透明度
effect-channels-blue-other_lightness = 另一图层的亮度
effect-channels-blue-full = 全满
effect-channels-blue-none = 全空
effect-channels-alpha = 不透明度来源
effect-channels-alpha-red = 红色
effect-channels-alpha-green = 绿色
effect-channels-alpha-blue = 蓝色
effect-channels-alpha-alpha = 不透明度
effect-channels-alpha-lightness = 亮度
effect-channels-alpha-other_red = 另一图层的红色
effect-channels-alpha-other_green = 另一图层的绿色
effect-channels-alpha-other_blue = 另一图层的蓝色
effect-channels-alpha-other_alpha = 另一图层的不透明度
effect-channels-alpha-other_lightness = 另一图层的亮度
effect-channels-alpha-full = 全满
effect-channels-alpha-none = 全空
effect-channels-map = 另一图层
effect-channels-place = 图层位置
effect-channels-place-stretched = 拉伸至图层
effect-channels-place-in_place = 原位

effect-channel_space = 通道转为色相或亮度
effect-channel_space-space = 通道变为
effect-channel_space-space-hsl = 色相、饱和度、亮度
effect-channel_space-space-hsv = 色相、饱和度、明度
effect-channel_space-space-yuv = YUV
effect-channel_space-back = 还原为红、绿、蓝

effect-invert = 反相
effect-invert-channel = 通道
effect-invert-channel-rgb = 所有颜色
effect-invert-channel-red = 红色
effect-invert-channel-green = 绿色
effect-invert-channel-blue = 蓝色
effect-invert-channel-alpha = 不透明度
effect-invert-channel-lightness = 明度
effect-invert-amount = 数量

effect-layer_matte = 由图层生成遮罩
effect-layer_matte-map = 图层（无：自身）
effect-layer_matte-place = 图层位置
effect-layer_matte-place-stretched = 拉伸至图层
effect-layer_matte-place-in_place = 原位
effect-layer_matte-channel = 遮罩依据
effect-layer_matte-channel-alpha = 不透明度
effect-layer_matte-channel-lightness = 亮度
effect-layer_matte-channel-red = 红色
effect-layer_matte-channel-green = 绿色
effect-layer_matte-channel-blue = 蓝色
effect-layer_matte-invert = 反过来
effect-layer_matte-keep_own = 保持透明部分

effect-unmult = 去除黑色
effect-unmult-black = 黑色上限

effect-matte_clean = 清理遮罩
effect-matte_clean-clip_black = 透明上限
effect-matte_clean-clip_white = 不透明下限
effect-matte_clean-specks = 斑点大小
effect-matte_clean-holes = 孔洞大小
effect-matte_clean-view = 显示
effect-matte_clean-view-result = 结果
effect-matte_clean-view-matte = 遮罩

effect-matte_edge = 遮罩边缘
effect-matte_edge-shift = 移动边缘
effect-matte_edge-softness = 柔和度
effect-matte_edge-second_shift = 再次移动
effect-matte_edge-sides = 不动图层边界
effect-matte_edge-view = 显示
effect-matte_edge-view-result = 结果
effect-matte_edge-view-matte = 遮罩

effect-matte_steady = 稳定遮罩
effect-matte_steady-frames = 前后帧数
effect-matte_steady-amount = 数量
effect-matte_steady-limit = 最大抖动
effect-matte_steady-view = 显示
effect-matte_steady-view-result = 结果
effect-matte_steady-view-matte = 遮罩

# Echoes come after the layer, or before it if the seconds are negative.
effect-echo = 重影
effect-echo-delay = 间隔（秒）
effect-echo-count = 重影数量
effect-echo-strength = 首个重影强度
effect-echo-fade = 逐个减弱
effect-echo-mode = 叠加方式
effect-echo-mode-behind = 在图层后面
effect-echo-mode-in_front = 在图层前面
effect-echo-mode-add = 相加
effect-echo-mode-screen = 屏幕
effect-echo-mode-lighter = 取较亮者
effect-echo-mode-darker = 取较暗者
effect-echo-mode-average = 平均

# Choppy movement: fewer pictures a second than the composition has.
# For film that was shot with a short exposure, or drawn.
effect-motion_trail = 根据画面的运动模糊
effect-motion_trail-shutter = 快门角度

effect-posterize_time = 跳帧动作
effect-posterize_time-rate = 每秒画面数

effect-time_displacement = 时间错位
effect-time_displacement-map = 贴图（无：自身）
effect-time_displacement-place = 贴图位置
effect-time_displacement-place-stretched = 拉伸至图层
effect-time_displacement-place-in_place = 原位
effect-time_displacement-time = 黑白秒数
effect-time_displacement-steps = 每秒时刻数
effect-time_displacement-mix = 混合相邻时刻
