# SPDX-License-Identifier: GPL-3.0-only
# Effects: effect-<effect> is its name, effect-<effect>-<parameter> that of a parameter, and
# with -<item> after it that of a choice in a menu.

effects-category-blur = ブラーとシャープ
effects-category-channel = チャンネル
effects-category-color = カラー
effects-category-control = エクスプレッション制御
effects-category-distort = ディストーション
effects-category-generate = 描画
effects-category-key = キーイング
effects-category-noise = ノイズとグレイン
effects-category-stylize = スタイライズ
effects-category-time = 時間
effects-category-transition = トランジション

effects-search = エフェクトとプリセットを検索
effects-presets = マイプリセット
effects-apply = 選択したレイヤーに適用
effects-add = エフェクトを追加
effects-on = エフェクトはオンです
pick-color = 画像から色を取る
pick-objects = 画像からオブジェクトを選ぶ
effects-reset = リセット
effects-pick-layer = エフェクトをかけるには、画像のあるレイヤーを選択してください
effects-none = エフェクトがありません
effects-none-hint = ここにドラッグするか、プラスで追加してください
effects-no-picture = このレイヤーには変更できる画像がありませんが、エクスプレッション用の制御を追加できます
effects-only-sound = このレイヤーは音声だけです。見えるようにするには「描画」から「音声スペクトラム」か「音声波形」を追加してください。エクスプレッション用の制御も追加できます
effects-locked = レイヤーはロックされています
effects-unknown = このバージョンのプログラムにはこのエフェクトがありません。プロジェクトにはそのまま残ります
effects-preset-title = プリセットを保存
effects-preset-replaces = 同じ名前のプリセットを置き換えます
effects-preset-saved = プリセットを保存しました：{ $name }
effects-preset-failed = プリセットを変更できませんでした：{ $why }
effects-delete-preset = プリセットを削除
effects-delete-for-good = 完全に削除
effects-broken-presets = { $n ->
   *[other] { $n } 個のプリセットファイルを読み込めません
}

curve-add = ポイントを追加
curve-point = ポイント { $n }
curve-input = 入力
curve-output = 出力
curve-delete = ポイントを削除
curve-straight = 直線にする

table-choose = ファイルを選択…
table-missing = { $file } が見つからないため、エフェクトは何も変更しません
table-unreadable = { $file } を LUT として読み込めないため、エフェクトは何も変更しません

effect-box_blur = ボックスブラー
effect-box_blur-radius = 半径
effect-box_blur-iterations = 繰り返し
effect-box_blur-directions = 方向
effect-box_blur-directions-both = 水平と垂直
effect-box_blur-directions-across = 水平
effect-box_blur-directions-down = 垂直
effect-box_blur-keep_shape = 輪郭を維持

effect-channel_blur = チャンネルブラー
effect-channel_blur-red = 赤の半径
effect-channel_blur-green = 緑の半径
effect-channel_blur-blue = 青の半径
effect-channel_blur-alpha = 不透明度の半径
effect-channel_blur-directions = 方向
effect-channel_blur-directions-both = 水平と垂直
effect-channel_blur-directions-across = 水平
effect-channel_blur-directions-down = 垂直

effect-directional_blur = 方向ブラー
effect-directional_blur-direction = 方向
effect-directional_blur-length = 長さ

effect-gaussian_blur = ガウスブラー
effect-gaussian_blur-radius = 半径
effect-gaussian_blur-directions = 方向
effect-gaussian_blur-directions-both = 水平と垂直
effect-gaussian_blur-directions-across = 水平
effect-gaussian_blur-directions-down = 垂直
effect-gaussian_blur-keep_shape = 輪郭を維持

effect-lens_blur = レンズブラー
effect-lens_blur-radius = 半径
effect-lens_blur-shape = 絞りの形
effect-lens_blur-shape-circle = 円
effect-lens_blur-shape-three = 羽根 3 枚
effect-lens_blur-shape-four = 羽根 4 枚
effect-lens_blur-shape-five = 羽根 5 枚
effect-lens_blur-shape-six = 羽根 6 枚
effect-lens_blur-shape-seven = 羽根 7 枚
effect-lens_blur-shape-eight = 羽根 8 枚
effect-lens_blur-rotation = 回転
effect-lens_blur-roundness = 丸み
effect-lens_blur-highlights = 明部の強さ
effect-lens_blur-threshold = 明部しきい値
effect-lens_blur-map = 深度マップ
effect-lens_blur-place = マップの配置
effect-lens_blur-place-stretched = レイヤーに合わせて伸縮
effect-lens_blur-place-in_place = 元の位置
effect-lens_blur-focus = ピントの合う深度

effect-map_blur = マップブラー
effect-map_blur-radius = 半径
effect-map_blur-map = マップレイヤー
effect-map_blur-place = マップの配置
effect-map_blur-place-stretched = レイヤーに合わせて伸縮
effect-map_blur-place-in_place = 元の位置
effect-map_blur-invert = 暗部をぼかす

effect-sharpen = シャープ
effect-sharpen-amount = 量
effect-sharpen-radius = 半径
effect-sharpen-threshold = しきい値

effect-spin_blur = 回転ブラー
effect-spin_blur-center = 中心
effect-spin_blur-angle = 角度

effect-surface_blur = 輪郭を保つブラー
effect-surface_blur-radius = 半径
effect-surface_blur-threshold = しきい値
effect-surface_blur-view = 表示
effect-surface_blur-view-picture = 画像
effect-surface_blur-view-edges = 輪郭
effect-surface_blur-view-both = 画像に輪郭を重ねる

effect-zoom_blur = ズームブラー
effect-zoom_blur-center = 中心
effect-zoom_blur-amount = 量

effect-color_balance = カラーバランス
effect-color_balance-shadow_red = 暗部：レッド
effect-color_balance-shadow_green = 暗部：グリーン
effect-color_balance-shadow_blue = 暗部：ブルー
effect-color_balance-middle_red = 中間：レッド
effect-color_balance-middle_green = 中間：グリーン
effect-color_balance-middle_blue = 中間：ブルー
effect-color_balance-light_red = 明部：レッド
effect-color_balance-light_green = 明部：グリーン
effect-color_balance-light_blue = 明部：ブルー
effect-color_balance-keep_light = 輝度を保持

effect-curves = トーンカーブ
effect-curves-all = すべてのカラー
effect-curves-red = レッド
effect-curves-green = グリーン
effect-curves-blue = ブルー
effect-curves-alpha = アルファ

effect-exposure = 露出
effect-exposure-stops = 段数
effect-exposure-offset = オフセット
effect-exposure-gamma = ガンマ

effect-hue_saturation = 色相/彩度
effect-hue_saturation-range = カラー
effect-hue_saturation-range-all = すべて
effect-hue_saturation-range-reds = レッド系
effect-hue_saturation-range-yellows = イエロー系
effect-hue_saturation-range-greens = グリーン系
effect-hue_saturation-range-cyans = シアン系
effect-hue_saturation-range-blues = ブルー系
effect-hue_saturation-range-magentas = マゼンタ系
effect-hue_saturation-hue = 色相
effect-hue_saturation-saturation = 彩度
effect-hue_saturation-lightness = 明度
effect-hue_saturation-colorize = 色彩の統一

effect-levels = レベル補正
effect-levels-channel = チャンネル
effect-levels-channel-all = すべてのカラー
effect-levels-channel-red = レッド
effect-levels-channel-green = グリーン
effect-levels-channel-blue = ブルー
effect-levels-channel-alpha = アルファ
effect-levels-black = 黒入力
effect-levels-white = 白入力
effect-levels-gamma = ガンマ
effect-levels-out_black = 黒出力
effect-levels-out_white = 白出力
effect-levels-clip_black = 黒をクリップ
effect-levels-clip_white = 白をクリップ

effect-lut = LUT を適用
effect-lut-file = ファイル
effect-lut-amount = 量

effect-photo_filter = レンズフィルター
effect-photo_filter-color = カラー
effect-photo_filter-density = 濃度
effect-photo_filter-keep_light = 輝度を保持

effect-tint = 色合い
effect-tint-black = 黒の置き換え先
effect-tint-white = 白の置き換え先
effect-tint-amount = 量

effect-tritone = トライトーン
effect-tritone-shadows = シャドウ
effect-tritone-middle = ミッドトーン
effect-tritone-highlights = ハイライト
effect-tritone-amount = 量

effect-fill = 塗り
effect-fill-color = カラー
effect-fill-amount = 量

effect-four_colors = 4 色グラデーション
effect-four_colors-point_1 = ポイント 1
effect-four_colors-color_1 = 色 1
effect-four_colors-point_2 = ポイント 2
effect-four_colors-color_2 = 色 2
effect-four_colors-point_3 = ポイント 3
effect-four_colors-color_3 = 色 3
effect-four_colors-point_4 = ポイント 4
effect-four_colors-color_4 = 色 4
effect-four_colors-softness = 柔らかさ
effect-four_colors-scatter = 拡散
effect-four_colors-amount = 量

effect-gradient = グラデーション
effect-gradient-start = 開始
effect-gradient-start_color = 開始色
effect-gradient-end = 終了
effect-gradient-end_color = 終了色
effect-gradient-shape = 形状
effect-gradient-shape-linear = 線形グラデーション
effect-gradient-shape-radial = 円形グラデーション
effect-gradient-scatter = 拡散
effect-gradient-amount = 量

effect-drop_shadow = ドロップシャドウ
effect-drop_shadow-color = カラー
effect-drop_shadow-opacity = 不透明度
effect-drop_shadow-direction = 方向
effect-drop_shadow-distance = 距離
effect-drop_shadow-softness = 柔らかさ
effect-drop_shadow-only = シャドウのみ

effect-glow = グロー
effect-glow-threshold = しきい値
effect-glow-radius = 半径
effect-glow-intensity = 強度
effect-glow-colors = カラーの元
effect-glow-colors-own = レイヤーの色
effect-glow-colors-chosen = 選んだ色
effect-glow-color = カラー
effect-glow-mode = モード
effect-glow-mode-add = 加算
effect-glow-mode-screen = スクリーン
effect-glow-only = グローのみ

effect-mirror = ミラー
effect-mirror-center = 中心
effect-mirror-angle = 角度

effect-offset = オフセット
effect-offset-center = 中心の移動先
effect-offset-original = 元画像の割合

effect-gradient_wipe = グラデーションワイプ
effect-gradient_wipe-completion = 進行度
effect-gradient_wipe-softness = 柔らかさ
effect-gradient_wipe-invert = 明部から
effect-gradient_wipe-map = マップレイヤー
effect-gradient_wipe-place = マップの配置
effect-gradient_wipe-place-stretched = レイヤーに合わせて伸縮
effect-gradient_wipe-place-in_place = 元の位置

effect-linear_wipe = リニアワイプ
effect-linear_wipe-completion = 進行度
effect-linear_wipe-angle = 方向
effect-linear_wipe-feather = 境界のぼかし

effect-radial_wipe = 時計ワイプ
effect-radial_wipe-completion = 進行度
effect-radial_wipe-start = 開始角度
effect-radial_wipe-center = 中心
effect-radial_wipe-way = 回る向き
effect-radial_wipe-way-clockwise = 時計回り
effect-radial_wipe-way-counterclockwise = 反時計回り
effect-radial_wipe-way-both = 両方向
effect-radial_wipe-feather = 境界のぼかし

effect-motion_tile = タイル
effect-motion_tile-center = タイルの中心
effect-motion_tile-tile_width = タイルの幅
effect-motion_tile-tile_height = タイルの高さ
effect-motion_tile-output_width = 出力の幅
effect-motion_tile-output_height = 出力の高さ
effect-motion_tile-mirror = 端をミラー
effect-motion_tile-phase = 位相
effect-motion_tile-rows = 行をずらす

effect-transform = トランスフォーム
effect-transform-anchor = アンカーポイント
effect-transform-position = 位置
effect-transform-uniform = 縦横比を固定
effect-transform-scale = スケール
effect-transform-scale_width = 幅のスケール
effect-transform-skew = 歪曲
effect-transform-skew_axis = 歪曲軸
effect-transform-rotation = 回転
effect-transform-opacity = 不透明度

effect-bend = 曲げ
effect-bend-kind = 形状
effect-bend-kind-arc = 弧
effect-bend-kind-arc_lower = 下の辺
effect-bend-kind-arc_upper = 上の辺
effect-bend-kind-arch = アーチ
effect-bend-kind-bulge = 樽
effect-bend-kind-flag = 旗
effect-bend-kind-wave = 内側の波
effect-bend-kind-fish = 魚
effect-bend-kind-rise = 上昇
effect-bend-kind-inflate = ふくらませる
effect-bend-kind-squeeze = 押しつぶす
effect-bend-kind-shell_lower = 貝殻（下端）
effect-bend-kind-shell_upper = 貝殻（上端）
effect-bend-axis = 曲げる方向
effect-bend-axis-across = 幅に沿って
effect-bend-axis-down = 高さに沿って
effect-bend-bend = 曲げの強さ
effect-bend-horizontal = 横に傾ける
effect-bend-vertical = 奥に傾ける

effect-bulge = 膨張
effect-bulge-center = 中心
effect-bulge-horizontal = 水平半径
effect-bulge-vertical = 垂直半径
effect-bulge-amount = 量

effect-corner_pin = コーナーピン
effect-corner_pin-upper_left = 左上
effect-corner_pin-upper_right = 右上
effect-corner_pin-lower_left = 左下
effect-corner_pin-lower_right = 右下

effect-displacement_map = ディスプレイスメントマップ
effect-displacement_map-map = マップレイヤー
effect-displacement_map-place = マップの配置
effect-displacement_map-place-stretched = レイヤーに合わせて伸縮
effect-displacement_map-place-in_place = 元の位置
effect-displacement_map-horizontal_by = 水平の基準
effect-displacement_map-horizontal_by-red = レッド
effect-displacement_map-horizontal_by-green = グリーン
effect-displacement_map-horizontal_by-blue = ブルー
effect-displacement_map-horizontal_by-alpha = アルファ
effect-displacement_map-horizontal_by-luminance = 輝度
effect-displacement_map-horizontal_by-lightness = 明度
effect-displacement_map-horizontal_by-saturation = 彩度
effect-displacement_map-horizontal_by-hue = 色相
effect-displacement_map-horizontal_by-off = オフ
effect-displacement_map-horizontal = 水平の最大値
effect-displacement_map-vertical_by = 垂直の基準
effect-displacement_map-vertical_by-red = レッド
effect-displacement_map-vertical_by-green = グリーン
effect-displacement_map-vertical_by-blue = ブルー
effect-displacement_map-vertical_by-alpha = アルファ
effect-displacement_map-vertical_by-luminance = 輝度
effect-displacement_map-vertical_by-lightness = 明度
effect-displacement_map-vertical_by-saturation = 彩度
effect-displacement_map-vertical_by-hue = 色相
effect-displacement_map-vertical_by-off = オフ
effect-displacement_map-vertical = 垂直の最大値
effect-displacement_map-wrap = 端で折り返す

effect-lens_distortion = レンズのゆがみ
effect-lens_distortion-field_of_view = 画角
effect-lens_distortion-reverse = 直線にする
effect-lens_distortion-along = 測る方向
effect-lens_distortion-along-width = 幅
effect-lens_distortion-along-height = 高さ
effect-lens_distortion-along-diagonal = 対角線
effect-lens_distortion-center = 中心

effect-enlarge = ディテールを保って拡大
effect-enlarge-center = 中心
effect-enlarge-scale = スケール
effect-enlarge-detail = ディテール
effect-enlarge-noise = ノイズを除去

effect-reshape = 輪郭の変形
effect-reshape-first = 最初の輪郭
effect-reshape-second = 次の輪郭
effect-reshape-limit = 境界
effect-reshape-amount = 適用量
effect-reshape-shift = 輪郭に沿ったずれ

effect-smear = 引き伸ばし
effect-smear-part = 部分
effect-smear-way = パス
effect-smear-amount = 適用量
effect-smear-reach = 範囲
effect-smear-turn = 回転
effect-smear-size = 終了時のサイズ

effect-magnify = 虫めがね
effect-magnify-center = 中心
effect-magnify-magnification = 拡大率
effect-magnify-size = サイズ
effect-magnify-link = 倍率に合わせて拡大
effect-magnify-link-none = なし
effect-magnify-link-size = サイズ
effect-magnify-link-size_and_feather = サイズとぼかし
effect-magnify-shape = 形状
effect-magnify-shape-circle = 円
effect-magnify-shape-square = 正方形
effect-magnify-feather = 境界のぼかし
effect-magnify-opacity = 不透明度
effect-magnify-blend = 描画モード
effect-magnify-blend-normal = 通常
effect-magnify-blend-darken = 比較（暗）
effect-magnify-blend-multiply = 乗算
effect-magnify-blend-color_burn = 焼き込みカラー
effect-magnify-blend-linear_burn = 焼き込みリニア
effect-magnify-blend-darker_color = カラー比較（暗）
effect-magnify-blend-add = 加算
effect-magnify-blend-lighten = 比較（明）
effect-magnify-blend-screen = スクリーン
effect-magnify-blend-color_dodge = 覆い焼きカラー
effect-magnify-blend-lighter_color = カラー比較（明）
effect-magnify-blend-overlay = オーバーレイ
effect-magnify-blend-soft_light = ソフトライト
effect-magnify-blend-hard_light = ハードライト
effect-magnify-blend-linear_light = リニアライト
effect-magnify-blend-vivid_light = ビビッドライト
effect-magnify-blend-pin_light = ピンライト
effect-magnify-blend-hard_mix = ハードミックス
effect-magnify-blend-difference = 差
effect-magnify-blend-exclusion = 除外
effect-magnify-blend-subtract = 減算
effect-magnify-blend-divide = 除算
effect-magnify-blend-hue = 色相
effect-magnify-blend-saturation = 彩度
effect-magnify-blend-color = カラー
effect-magnify-blend-luminosity = 輝度

effect-polar = 極座標
effect-polar-kind = 変換
effect-polar-kind-to_disc = レイヤーを円盤に
effect-polar-kind-to_flat = 円盤をレイヤーに
effect-polar-amount = 量

effect-ripple = 波紋
effect-ripple-center = 中心
effect-ripple-radius = 半径
effect-ripple-kind = 種類
effect-ripple-kind-straight = まっすぐ
effect-ripple-kind-round = 渦あり
effect-ripple-width = 波の幅
effect-ripple-height = 波の高さ
effect-ripple-phase = 位相

# For film from a camera that takes a picture row by row: what moves leans over.
effect-rolling_shutter = ローリングシャッター補正
effect-rolling_shutter-rate = 最初の行から最後の行までの時間
effect-rolling_shutter-scan = 最後の行の位置
effect-rolling_shutter-scan-down = 下
effect-rolling_shutter-scan-up = 上
effect-rolling_shutter-scan-right = 右
effect-rolling_shutter-scan-left = 左
effect-rolling_shutter-method = 補正の基準
effect-rolling_shutter-method-camera = カメラの動き
effect-rolling_shutter-method-pixels = 各ピクセルの動き
effect-rolling_shutter-fill = 端を埋める

effect-spherize = 球面
effect-spherize-center = 中心
effect-spherize-radius = 半径
effect-spherize-amount = 量

effect-turbulent_displace = 乱流で変形
effect-turbulent_displace-kind = 種類
effect-turbulent_displace-kind-turbulent = 乱流
effect-turbulent_displace-kind-twist = ねじれ
effect-turbulent_displace-kind-bulge = 膨張
effect-turbulent_displace-kind-horizontal = 水平
effect-turbulent_displace-kind-vertical = 垂直
effect-turbulent_displace-amount = 量
effect-turbulent_displace-size = サイズ
effect-turbulent_displace-offset = オフセット
effect-turbulent_displace-complexity = 複雑度
effect-turbulent_displace-evolution = 展開
effect-turbulent_displace-seed = ランダムシード
effect-turbulent_displace-pin = 動かない端
effect-turbulent_displace-pin-none = なし
effect-turbulent_displace-pin-all = すべて
effect-turbulent_displace-pin-sides = 左右
effect-turbulent_displace-pin-top_bottom = 上下
effect-turbulent_displace-pin-left = 左
effect-turbulent_displace-pin-top = 上
effect-turbulent_displace-pin-right = 右
effect-turbulent_displace-pin-bottom = 下

effect-twirl = 渦巻き
effect-twirl-center = 中心
effect-twirl-radius = 半径
effect-twirl-angle = 角度

effect-wave = 波
effect-wave-kind = 種類
effect-wave-kind-sine = サイン
effect-wave-kind-triangle = 三角
effect-wave-kind-square = 矩形
effect-wave-kind-sawtooth = のこぎり
effect-wave-kind-circles = 半円
effect-wave-kind-noise = ランダム
effect-wave-height = 波の高さ
effect-wave-width = 波の幅
effect-wave-direction = 方向
effect-wave-phase = 位相
effect-wave-pin = 動かない端
effect-wave-pin-none = なし
effect-wave-pin-all = すべて
effect-wave-pin-sides = 左右
effect-wave-pin-top_bottom = 上下
effect-wave-pin-left = 左
effect-wave-pin-top = 上
effect-wave-pin-right = 右
effect-wave-pin-bottom = 下

effect-beam = ビーム
effect-beam-start = 開始
effect-beam-end = 終了
effect-beam-length = 長さ
effect-beam-time = 時間
effect-beam-start_width = 始点の太さ
effect-beam-end_width = 終点の太さ
effect-beam-softness = 柔らかさ
effect-beam-inside = 内側の色
effect-beam-outside = 縁の色
effect-beam-blend = 描き方
effect-beam-blend-over = レイヤーの上に
effect-beam-blend-inside = レイヤーのある所だけ
effect-beam-blend-alone = レイヤーなしで
effect-beam-amount = 量

effect-cells = セル
effect-cells-kind = 種類
effect-cells-kind-bubbles = 泡
effect-cells-kind-borders = 境界
effect-cells-kind-plates = プレート
effect-cells-size = サイズ
effect-cells-offset = オフセット
effect-cells-disorder = 乱れ
effect-cells-contrast = コントラスト
effect-cells-invert = 反転
effect-cells-evolution = 展開
effect-cells-seed = ランダムシード
effect-cells-dark = 暗い色
effect-cells-bright = 明るい色
effect-cells-blend = 描き方
effect-cells-blend-over = レイヤーの上に
effect-cells-blend-inside = レイヤーのある所だけ
effect-cells-blend-alone = レイヤーなしで
effect-cells-amount = 量

effect-checkerboard = 市松模様
effect-checkerboard-anchor = アンカー
effect-checkerboard-width = マスの幅
effect-checkerboard-height = マスの高さ
effect-checkerboard-color = カラー
effect-checkerboard-blend = 描き方
effect-checkerboard-blend-over = レイヤーの上に
effect-checkerboard-blend-inside = レイヤーのある所だけ
effect-checkerboard-blend-alone = レイヤーなしで
effect-checkerboard-amount = 量

effect-ellipse = 楕円
effect-ellipse-center = 中心
effect-ellipse-width = 幅
effect-ellipse-height = 高さ
effect-ellipse-thickness = 輪の太さ
effect-ellipse-feather = 境界のぼかし
effect-ellipse-invert = 反転
effect-ellipse-color = カラー
effect-ellipse-blend = 描き方
effect-ellipse-blend-over = レイヤーの上に
effect-ellipse-blend-inside = レイヤーのある所だけ
effect-ellipse-blend-alone = レイヤーなしで
effect-ellipse-amount = 量

effect-grid = グリッド
effect-grid-anchor = アンカー
effect-grid-width = マスの幅
effect-grid-height = マスの高さ
effect-grid-border = 線の太さ
effect-grid-color = カラー
effect-grid-blend = 描き方
effect-grid-blend-over = レイヤーの上に
effect-grid-blend-inside = レイヤーのある所だけ
effect-grid-blend-alone = レイヤーなしで
effect-grid-amount = 量

effect-lens_flare = レンズフレア
effect-lens_flare-light = 光源
effect-lens_flare-size = サイズ
effect-lens_flare-brightness = 明るさ
effect-lens_flare-color = カラー
effect-lens_flare-rays = 光条
effect-lens_flare-turn = 光条の回転
effect-lens_flare-ghosts = 反射
effect-lens_flare-blend = モード
effect-lens_flare-blend-add = 加算
effect-lens_flare-blend-screen = スクリーン
effect-lens_flare-blend-alone = レイヤーなしで

effect-lightning = 稲妻
effect-lightning-start = 開始
effect-lightning-end = 終了
effect-lightning-amplitude = 振れ幅
effect-lightning-detail = 細かさ
effect-lightning-branches = 枝分かれ
effect-lightning-width = 線の太さ
effect-lightning-glow = 光彩の半径
effect-lightning-core = 芯の色
effect-lightning-color = 光彩の色
effect-lightning-evolution = 展開
effect-lightning-seed = ランダムシード
effect-lightning-blend = 描き方
effect-lightning-blend-over = レイヤーの上に
effect-lightning-blend-inside = レイヤーのある所だけ
effect-lightning-blend-alone = レイヤーなしで
effect-lightning-amount = 量

effect-mask_stroke = マスクの線
effect-mask_stroke-mask = マスク
effect-mask_stroke-in_turn = マスクを順番に
effect-mask_stroke-color = カラー
effect-mask_stroke-width = 太さ
effect-mask_stroke-softness = 柔らかさ
effect-mask_stroke-spacing = 点の間隔
effect-mask_stroke-start = 開始
effect-mask_stroke-end = 終了
effect-mask_stroke-blend = 描き方
effect-mask_stroke-blend-over = レイヤーの上に
effect-mask_stroke-blend-inside = レイヤーのある所だけ
effect-mask_stroke-blend-alone = レイヤーなしで
effect-mask_stroke-blend-reveal = レイヤーを現す
effect-mask_stroke-amount = 量

# Sound as a picture: how strong each pitch is, and the wave.
effect-sound_spectrum = 音声スペクトラム
effect-sound_spectrum-sound = 音声の元
effect-sound_spectrum-channel = チャンネル
effect-sound_spectrum-channel-both = 両方
effect-sound_spectrum-channel-left = 左
effect-sound_spectrum-channel-right = 右
effect-sound_spectrum-start = 開始
effect-sound_spectrum-end = 終了
effect-sound_spectrum-form = 形状
effect-sound_spectrum-form-line = 直線
effect-sound_spectrum-form-circle = 開始点を中心とした円
effect-sound_spectrum-form-mask = マスクに沿って
effect-sound_spectrum-mask = マスク
effect-sound_spectrum-style = スタイル
effect-sound_spectrum-style-bars = バー
effect-sound_spectrum-style-line = 線
effect-sound_spectrum-style-dots = 点
effect-sound_spectrum-side = 描く側
effect-sound_spectrum-side-both = 両側
effect-sound_spectrum-side-above = 上側
effect-sound_spectrum-side-below = 下側
effect-sound_spectrum-bars = バーの数
effect-sound_spectrum-low = 最低周波数、Hz
effect-sound_spectrum-high = 最高周波数、Hz
effect-sound_spectrum-scale = 周波数の並べ方
effect-sound_spectrum-scale-octaves = オクターブごと
effect-sound_spectrum-scale-hertz = ヘルツで均等
effect-sound_spectrum-range = 最小レベル、最大より下の dB
effect-sound_spectrum-window = 平均する長さ、ミリ秒
effect-sound_spectrum-height = 高さ
effect-sound_spectrum-thickness = 太さ
effect-sound_spectrum-softness = 柔らかさ
effect-sound_spectrum-color = カラー
effect-sound_spectrum-blend = 描き方
effect-sound_spectrum-blend-over = レイヤーの上に
effect-sound_spectrum-blend-inside = レイヤーのある所だけ
effect-sound_spectrum-blend-alone = レイヤーなしで
effect-sound_spectrum-amount = 量
effect-sound_spectrum-color_end = 最大の高さでのカラー

effect-sound_wave = 音声波形
effect-sound_wave-sound = 音声の元
effect-sound_wave-channel = チャンネル
effect-sound_wave-channel-both = 両方
effect-sound_wave-channel-left = 左
effect-sound_wave-channel-right = 右
effect-sound_wave-start = 開始
effect-sound_wave-end = 終了
effect-sound_wave-form = 形状
effect-sound_wave-form-line = 直線
effect-sound_wave-form-circle = 開始点を中心とした円
effect-sound_wave-form-mask = マスクに沿って
effect-sound_wave-mask = マスク
effect-sound_wave-style = スタイル
effect-sound_wave-style-bars = バー
effect-sound_wave-style-line = 線
effect-sound_wave-style-dots = 点
effect-sound_wave-points = 点の数
effect-sound_wave-window = 表示する長さ、ミリ秒
effect-sound_wave-height = 高さ
effect-sound_wave-thickness = 太さ
effect-sound_wave-softness = 柔らかさ
effect-sound_wave-color = カラー
effect-sound_wave-blend = 描き方
effect-sound_wave-blend-over = レイヤーの上に
effect-sound_wave-blend-inside = レイヤーのある所だけ
effect-sound_wave-blend-alone = レイヤーなしで
effect-sound_wave-amount = 量

effect-color_key = カラーキー
effect-color_key-color = カラー
effect-color_key-tolerance = 許容量
effect-color_key-softness = 柔らかさ
effect-color_key-invert = この色だけ
effect-color_key-shift = 縁の移動
effect-color_key-edge_softness = 縁の柔らかさ
effect-color_key-sides = 端はそのまま
effect-color_key-view = 表示
effect-color_key-view-result = 結果
effect-color_key-view-matte = 残る部分

effect-cryptomatte = オブジェクトからマット
effect-cryptomatte-layer = オブジェクトのあるレイヤー（なし：自身）
effect-cryptomatte-group = グループ
effect-cryptomatte-objects = オブジェクト
effect-cryptomatte-invert = 反転
effect-cryptomatte-view = 表示
effect-cryptomatte-view-result = 結果
effect-cryptomatte-view-matte = 残る部分
effect-cryptomatte-view-colours = 全オブジェクトを色分け

effect-difference_key = 差分キー
effect-difference_key-map = 比較先
effect-difference_key-place = 配置
effect-difference_key-place-stretched = レイヤーに合わせて伸縮
effect-difference_key-place-in_place = 元の位置
effect-difference_key-tolerance = 許容量
effect-difference_key-softness = 柔らかさ
effect-difference_key-invert = 同じ所を残す
effect-difference_key-shift = 縁の移動
effect-difference_key-edge_softness = 縁の柔らかさ
effect-difference_key-sides = 端はそのまま
effect-difference_key-view = 表示
effect-difference_key-view-result = 結果
effect-difference_key-view-matte = 残る部分

effect-luma_key = 明るさキー
effect-luma_key-channel = 基準
effect-luma_key-channel-lightness = 明るさ
effect-luma_key-channel-red = レッド
effect-luma_key-channel-green = グリーン
effect-luma_key-channel-blue = ブルー
effect-luma_key-low = 残す下限
effect-luma_key-low_softness = 下限をぼかす
effect-luma_key-high = 残す上限
effect-luma_key-high_softness = 上限をぼかす
effect-luma_key-invert = 反転
effect-luma_key-shift = 縁の移動
effect-luma_key-edge_softness = 縁の柔らかさ
effect-luma_key-sides = 端はそのまま
effect-luma_key-view = 表示
effect-luma_key-view-result = 結果
effect-luma_key-view-matte = 残る部分

effect-range_key = 色域キー
effect-range_key-hue = 色相
effect-range_key-hue_width = 色相の幅
effect-range_key-saturation_low = 彩度の下限
effect-range_key-saturation_high = 彩度の上限
effect-range_key-brightness_low = 明るさの下限
effect-range_key-brightness_high = 明るさの上限
effect-range_key-softness = 柔らかさ
effect-range_key-invert = この範囲だけ
effect-range_key-shift = 縁の移動
effect-range_key-edge_softness = 縁の柔らかさ
effect-range_key-sides = 端はそのまま
effect-range_key-view = 表示
effect-range_key-view-result = 結果
effect-range_key-view-matte = 残る部分

effect-screen_key = グリーンバックキー
effect-screen_key-color = 背景の色
effect-screen_key-protect = 他の色を保護
effect-screen_key-gain = 強さ
effect-screen_key-edge = 縁の幅
effect-screen_key-clip_black = 透明の上限
effect-screen_key-clip_white = 不透明の下限
effect-screen_key-shift = 縁の移動
effect-screen_key-edge_softness = 縁の柔らかさ
effect-screen_key-sides = 端はそのまま
effect-screen_key-view = 表示
effect-screen_key-view-result = 結果
effect-screen_key-view-matte = 残る部分

effect-spill = スピル除去
effect-spill-color = 背景の色
effect-spill-amount = 量
effect-spill-protect = 他の色を保護
effect-spill-keep_light = 輝度を保持
effect-spill-tint = 光の色

effect-fractal_noise = フラクタルノイズ
effect-fractal_noise-kind = 種類
effect-fractal_noise-kind-basic = 基本
effect-fractal_noise-kind-turbulent = 乱流
effect-fractal_noise-kind-ridged = 尾根
effect-fractal_noise-invert = 反転
effect-fractal_noise-contrast = コントラスト
effect-fractal_noise-brightness = 明るさ
effect-fractal_noise-size = サイズ
effect-fractal_noise-stretch = 伸縮
effect-fractal_noise-rotation = 回転
effect-fractal_noise-offset = オフセット
effect-fractal_noise-complexity = 複雑度
effect-fractal_noise-influence = 細部の強さ
effect-fractal_noise-detail = 細部のサイズ
effect-fractal_noise-evolution = 展開
effect-fractal_noise-cycle = ループ（回転）
effect-fractal_noise-seed = ランダムシード
effect-fractal_noise-amount = 量

effect-dust_and_scratches = ほこりと傷
effect-dust_and_scratches-radius = 半径
effect-dust_and_scratches-threshold = しきい値

effect-grain = グレインを追加
effect-grain-amount = 量
effect-grain-size = サイズ
effect-grain-color = カラー
effect-grain-shadows = シャドウ
effect-grain-midtones = ミッドトーン
effect-grain-highlights = ハイライト
effect-grain-moves = フレームごとに変える
effect-grain-seed = ランダムシード

effect-match_grain = グレインを合わせる
effect-match_grain-like = 見本
effect-match_grain-place = 位置
effect-match_grain-place-stretched = レイヤーに合わせて伸縮
effect-match_grain-place-in_place = コンポジションでの位置のまま
effect-match_grain-amount = 量
effect-match_grain-color = カラー
effect-match_grain-moves = フレームごとに変える
effect-match_grain-seed = ランダムシード

effect-median = メディアン
effect-median-radius = 半径
effect-median-alpha = アルファにも適用

effect-noise = ノイズ
effect-noise-amount = 量
effect-noise-kind = 種類
effect-noise-kind-even = 均一
effect-noise-kind-bell = ガウス
effect-noise-color = カラー
effect-noise-moves = フレームごとに変える
effect-noise-seed = ランダムシード

effect-remove_grain = グレインを除去
effect-remove_grain-amount = 明るさのグレイン
effect-remove_grain-color = カラーのグレイン
effect-remove_grain-frames = 前後のフレームを使う
effect-remove_grain-view = 表示
effect-remove_grain-view-result = 結果
effect-remove_grain-view-grain = 取り除く部分

effects-no-layer = なし
effects-no-objects = ファイルにオブジェクトなし
effects-this-layer = このレイヤー
effects-all-masks = すべてのマスク
effects-no-mask = マスクなし
effects-no-masks = マスクはまだありません
effects-mask-gone = 削除されたマスク
effects-is-on = オン
effects-off = オフ
effects-names-hint = 1 行に 1 つ

effect-angle_control = 角度制御
effect-angle_control-angle = 角度

effect-checkbox_control = チェックボックス制御
effect-checkbox_control-checkbox = チェックボックス

effect-color_control = カラー制御
effect-color_control-color = カラー

effect-dropdown_menu_control = メニュー制御
effect-dropdown_menu_control-menu = メニュー
effect-dropdown_menu_control-items = 項目

effect-layer_control = レイヤー制御
effect-layer_control-layer = レイヤー

effect-point_control = ポイント制御
effect-point_control-point = ポイント

effect-slider_control = スライダー制御
effect-slider_control-slider = スライダー

effect-channels = チャンネルの入れ替え
effect-channels-red = レッドの元
effect-channels-red-red = レッド
effect-channels-red-green = グリーン
effect-channels-red-blue = ブルー
effect-channels-red-alpha = 不透明度
effect-channels-red-lightness = 明るさ
effect-channels-red-other_red = 別レイヤーのレッド
effect-channels-red-other_green = 別レイヤーのグリーン
effect-channels-red-other_blue = 別レイヤーのブルー
effect-channels-red-other_alpha = 別レイヤーの不透明度
effect-channels-red-other_lightness = 別レイヤーの明るさ
effect-channels-red-full = 最大
effect-channels-red-none = ゼロ
effect-channels-green = グリーンの元
effect-channels-green-red = レッド
effect-channels-green-green = グリーン
effect-channels-green-blue = ブルー
effect-channels-green-alpha = 不透明度
effect-channels-green-lightness = 明るさ
effect-channels-green-other_red = 別レイヤーのレッド
effect-channels-green-other_green = 別レイヤーのグリーン
effect-channels-green-other_blue = 別レイヤーのブルー
effect-channels-green-other_alpha = 別レイヤーの不透明度
effect-channels-green-other_lightness = 別レイヤーの明るさ
effect-channels-green-full = 最大
effect-channels-green-none = ゼロ
effect-channels-blue = ブルーの元
effect-channels-blue-red = レッド
effect-channels-blue-green = グリーン
effect-channels-blue-blue = ブルー
effect-channels-blue-alpha = 不透明度
effect-channels-blue-lightness = 明るさ
effect-channels-blue-other_red = 別レイヤーのレッド
effect-channels-blue-other_green = 別レイヤーのグリーン
effect-channels-blue-other_blue = 別レイヤーのブルー
effect-channels-blue-other_alpha = 別レイヤーの不透明度
effect-channels-blue-other_lightness = 別レイヤーの明るさ
effect-channels-blue-full = 最大
effect-channels-blue-none = ゼロ
effect-channels-alpha = 不透明度の元
effect-channels-alpha-red = レッド
effect-channels-alpha-green = グリーン
effect-channels-alpha-blue = ブルー
effect-channels-alpha-alpha = 不透明度
effect-channels-alpha-lightness = 明るさ
effect-channels-alpha-other_red = 別レイヤーのレッド
effect-channels-alpha-other_green = 別レイヤーのグリーン
effect-channels-alpha-other_blue = 別レイヤーのブルー
effect-channels-alpha-other_alpha = 別レイヤーの不透明度
effect-channels-alpha-other_lightness = 別レイヤーの明るさ
effect-channels-alpha-full = 最大
effect-channels-alpha-none = ゼロ
effect-channels-map = 別レイヤー
effect-channels-place = 配置
effect-channels-place-stretched = レイヤーに合わせて伸縮
effect-channels-place-in_place = 元の位置

effect-channel_space = チャンネルを色相や明るさに
effect-channel_space-space = 変換先
effect-channel_space-space-hsl = 色相・彩度・輝度
effect-channel_space-space-hsv = 色相・彩度・明度
effect-channel_space-space-yuv = YUV
effect-channel_space-back = 赤・緑・青に戻す

effect-invert = 階調の反転
effect-invert-channel = チャンネル
effect-invert-channel-rgb = すべてのカラー
effect-invert-channel-red = レッド
effect-invert-channel-green = グリーン
effect-invert-channel-blue = ブルー
effect-invert-channel-alpha = 不透明度
effect-invert-channel-lightness = 明度
effect-invert-amount = 量

effect-layer_matte = レイヤーからマット
effect-layer_matte-map = レイヤー（なし：自身）
effect-layer_matte-place = 配置
effect-layer_matte-place-stretched = レイヤーに合わせて伸縮
effect-layer_matte-place-in_place = 元の位置
effect-layer_matte-channel = マットの基準
effect-layer_matte-channel-alpha = 不透明度
effect-layer_matte-channel-lightness = 明るさ
effect-layer_matte-channel-red = レッド
effect-layer_matte-channel-green = グリーン
effect-layer_matte-channel-blue = ブルー
effect-layer_matte-invert = 逆にする
effect-layer_matte-keep_own = 透明を保つ

effect-unmult = 黒を取り除く
effect-unmult-black = 黒の上限

effect-matte_clean = マットの掃除
effect-matte_clean-clip_black = 透明の上限
effect-matte_clean-clip_white = 不透明の下限
effect-matte_clean-specks = 消す点の大きさ
effect-matte_clean-holes = 埋める穴の大きさ
effect-matte_clean-view = 表示
effect-matte_clean-view-result = 結果
effect-matte_clean-view-matte = マット

effect-matte_edge = マットの縁
effect-matte_edge-shift = 縁の移動
effect-matte_edge-softness = 柔らかさ
effect-matte_edge-second_shift = さらに移動
effect-matte_edge-sides = 端はそのまま
effect-matte_edge-view = 表示
effect-matte_edge-view-result = 結果
effect-matte_edge-view-matte = マット

effect-matte_steady = マットの安定
effect-matte_steady-frames = 前後のフレーム数
effect-matte_steady-amount = 量
effect-matte_steady-limit = 揺れの上限
effect-matte_steady-view = 表示
effect-matte_steady-view-result = 結果
effect-matte_steady-view-matte = マット

# Echoes come after the layer, or before it if the seconds are negative.
effect-echo = エコー
effect-echo-delay = 間隔（秒）
effect-echo-count = エコーの数
effect-echo-strength = 最初の強さ
effect-echo-fade = 減衰
effect-echo-mode = 重ね方
effect-echo-mode-behind = レイヤーの後ろ
effect-echo-mode-in_front = レイヤーの前
effect-echo-mode-add = 加算
effect-echo-mode-screen = スクリーン
effect-echo-mode-lighter = 明るいほう
effect-echo-mode-darker = 暗いほう
effect-echo-mode-average = 平均

# Choppy movement: fewer pictures a second than the composition has.
# For film that was shot with a short exposure, or drawn.
effect-motion_trail = 映像からのモーションブラー
effect-motion_trail-shutter = シャッター角度

effect-posterize_time = コマ落とし
effect-posterize_time-rate = コマ数／秒

effect-time_displacement = 時間のずれ
effect-time_displacement-map = マップ（なし：自身）
effect-time_displacement-place = マップの配置
effect-time_displacement-place-stretched = レイヤーに合わせて伸縮
effect-time_displacement-place-in_place = 元の位置
effect-time_displacement-time = 白黒の秒数
effect-time_displacement-steps = 時点数／秒
effect-time_displacement-mix = 時点を混ぜる
