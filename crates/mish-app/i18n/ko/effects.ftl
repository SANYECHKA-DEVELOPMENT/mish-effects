# SPDX-License-Identifier: GPL-3.0-only
# Effects: effect-<effect> is its name, effect-<effect>-<parameter> that of a parameter, and
# with -<item> after it that of a choice in a menu.

effects-category-blur = 흐림 및 선명
effects-category-channel = 채널
effects-category-color = 색상
effects-category-control = 표현식 컨트롤
effects-category-distort = 왜곡
effects-category-generate = 생성
effects-category-key = 키잉
effects-category-noise = 노이즈 및 그레인
effects-category-stylize = 스타일화
effects-category-time = 시간
effects-category-transition = 전환

effects-search = 효과 및 사전 설정 찾기
effects-presets = 내 사전 설정
effects-apply = 선택한 레이어에 적용
effects-add = 효과 추가
effects-on = 효과가 켜져 있음
pick-color = 그림에서 색상 가져오기
pick-objects = 그림에서 오브젝트 선택
effects-reset = 초기화
effects-pick-layer = 효과를 적용하려면 화면이 있는 레이어를 선택하세요
effects-none = 효과 없음
effects-none-hint = 여기로 끌어오거나 더하기 단추로 추가하세요
effects-no-picture = 이 레이어에는 바꿀 화면이 없지만 표현식용 컨트롤을 추가할 수 있습니다
effects-only-sound = 이 레이어는 소리만 납니다. 보이게 하려면 ‘생성’에서 ‘소리 스펙트럼’이나 ‘소리 파형’을 추가하세요. 표현식용 컨트롤도 추가할 수 있습니다
effects-locked = 레이어가 잠겨 있습니다
effects-unknown = 이 버전의 프로그램에는 이 효과가 없습니다. 프로젝트에는 그대로 남습니다
effects-preset-title = 사전 설정 저장
effects-preset-replaces = 이 이름의 사전 설정을 바꿉니다
effects-preset-saved = 사전 설정 저장됨: { $name }
effects-preset-failed = 사전 설정을 바꿀 수 없음: { $why }
effects-delete-preset = 사전 설정 삭제
effects-delete-for-good = 영구 삭제
effects-broken-presets = { $n ->
   *[other] 사전 설정 파일 { $n }개를 읽을 수 없습니다
}

curve-add = 점 추가
curve-point = 점 { $n }
curve-input = 입력
curve-output = 출력
curve-delete = 점 삭제
curve-straight = 직선으로 펴기

table-choose = 파일 선택…
table-missing = { $file } 파일을 찾을 수 없어 효과가 아무것도 바꾸지 않습니다
table-unreadable = { $file } 파일을 LUT로 읽을 수 없어 효과가 아무것도 바꾸지 않습니다

effect-box_blur = 상자 흐림
effect-box_blur-radius = 반경
effect-box_blur-iterations = 반복 횟수
effect-box_blur-directions = 방향
effect-box_blur-directions-both = 가로 및 세로
effect-box_blur-directions-across = 가로
effect-box_blur-directions-down = 세로
effect-box_blur-keep_shape = 윤곽 유지

effect-channel_blur = 채널 흐림
effect-channel_blur-red = 빨강 반경
effect-channel_blur-green = 초록 반경
effect-channel_blur-blue = 파랑 반경
effect-channel_blur-alpha = 불투명도 반경
effect-channel_blur-directions = 방향
effect-channel_blur-directions-both = 가로 및 세로
effect-channel_blur-directions-across = 가로
effect-channel_blur-directions-down = 세로

effect-directional_blur = 방향 흐림
effect-directional_blur-direction = 방향
effect-directional_blur-length = 길이

effect-gaussian_blur = 가우시안 흐림
effect-gaussian_blur-radius = 반경
effect-gaussian_blur-directions = 방향
effect-gaussian_blur-directions-both = 가로 및 세로
effect-gaussian_blur-directions-across = 가로
effect-gaussian_blur-directions-down = 세로
effect-gaussian_blur-keep_shape = 윤곽 유지

effect-lens_blur = 렌즈 흐림
effect-lens_blur-radius = 반경
effect-lens_blur-shape = 조리개 모양
effect-lens_blur-shape-circle = 원
effect-lens_blur-shape-three = 날 3개
effect-lens_blur-shape-four = 날 4개
effect-lens_blur-shape-five = 날 5개
effect-lens_blur-shape-six = 날 6개
effect-lens_blur-shape-seven = 날 7개
effect-lens_blur-shape-eight = 날 8개
effect-lens_blur-rotation = 회전
effect-lens_blur-roundness = 원형률
effect-lens_blur-highlights = 밝은 영역 강도
effect-lens_blur-threshold = 밝은 영역 임계값
effect-lens_blur-map = 깊이 맵
effect-lens_blur-place = 맵 배치
effect-lens_blur-place-stretched = 레이어에 맞춰 늘이기
effect-lens_blur-place-in_place = 제자리에
effect-lens_blur-focus = 초점이 맞는 깊이

effect-map_blur = 맵 흐림
effect-map_blur-radius = 반경
effect-map_blur-map = 맵 레이어
effect-map_blur-place = 맵 배치
effect-map_blur-place-stretched = 레이어에 맞춰 늘이기
effect-map_blur-place-in_place = 제자리에
effect-map_blur-invert = 어두운 곳 흐리게

effect-sharpen = 선명
effect-sharpen-amount = 양
effect-sharpen-radius = 반경
effect-sharpen-threshold = 임계값

effect-spin_blur = 회전 흐림
effect-spin_blur-center = 가운데
effect-spin_blur-angle = 각도

effect-surface_blur = 가장자리 보존 흐림
effect-surface_blur-radius = 반경
effect-surface_blur-threshold = 임계값
effect-surface_blur-view = 보기
effect-surface_blur-view-picture = 그림
effect-surface_blur-view-edges = 가장자리
effect-surface_blur-view-both = 그림 위에 가장자리

effect-zoom_blur = 줌 흐림
effect-zoom_blur-center = 가운데
effect-zoom_blur-amount = 양

effect-color_balance = 색상 균형
effect-color_balance-shadow_red = 어두움: 빨강
effect-color_balance-shadow_green = 어두움: 녹색
effect-color_balance-shadow_blue = 어두움: 파랑
effect-color_balance-middle_red = 중간: 빨강
effect-color_balance-middle_green = 중간: 녹색
effect-color_balance-middle_blue = 중간: 파랑
effect-color_balance-light_red = 밝음: 빨강
effect-color_balance-light_green = 밝음: 녹색
effect-color_balance-light_blue = 밝음: 파랑
effect-color_balance-keep_light = 광도 유지

effect-curves = 곡선
effect-curves-all = 모든 색상
effect-curves-red = 빨강
effect-curves-green = 녹색
effect-curves-blue = 파랑
effect-curves-alpha = 알파

effect-exposure = 노출
effect-exposure-stops = 스톱
effect-exposure-offset = 오프셋
effect-exposure-gamma = 감마

effect-hue_saturation = 색조/채도
effect-hue_saturation-range = 색상
effect-hue_saturation-range-all = 모두
effect-hue_saturation-range-reds = 빨강 계열
effect-hue_saturation-range-yellows = 노랑 계열
effect-hue_saturation-range-greens = 녹색 계열
effect-hue_saturation-range-cyans = 녹청 계열
effect-hue_saturation-range-blues = 파랑 계열
effect-hue_saturation-range-magentas = 자홍 계열
effect-hue_saturation-hue = 색조
effect-hue_saturation-saturation = 채도
effect-hue_saturation-lightness = 밝기
effect-hue_saturation-colorize = 색상화

effect-levels = 레벨
effect-levels-channel = 채널
effect-levels-channel-all = 모든 색상
effect-levels-channel-red = 빨강
effect-levels-channel-green = 녹색
effect-levels-channel-blue = 파랑
effect-levels-channel-alpha = 알파
effect-levels-black = 입력 검정
effect-levels-white = 입력 흰색
effect-levels-gamma = 감마
effect-levels-out_black = 출력 검정
effect-levels-out_white = 출력 흰색
effect-levels-clip_black = 검정 자르기
effect-levels-clip_white = 흰색 자르기

effect-lut = LUT 적용
effect-lut-file = 파일
effect-lut-amount = 양

effect-photo_filter = 포토 필터
effect-photo_filter-color = 색상
effect-photo_filter-density = 농도
effect-photo_filter-keep_light = 광도 유지

effect-tint = 색조 입히기
effect-tint-black = 검정을 다음으로
effect-tint-white = 흰색을 다음으로
effect-tint-amount = 양

effect-tritone = 삼색조
effect-tritone-shadows = 어두운 영역
effect-tritone-middle = 중간 영역
effect-tritone-highlights = 밝은 영역
effect-tritone-amount = 양

effect-fill = 칠
effect-fill-color = 색상
effect-fill-amount = 양

effect-four_colors = 4색 그라디언트
effect-four_colors-point_1 = 점 1
effect-four_colors-color_1 = 색상 1
effect-four_colors-point_2 = 점 2
effect-four_colors-color_2 = 색상 2
effect-four_colors-point_3 = 점 3
effect-four_colors-color_3 = 색상 3
effect-four_colors-point_4 = 점 4
effect-four_colors-color_4 = 색상 4
effect-four_colors-softness = 부드러움
effect-four_colors-scatter = 분산
effect-four_colors-amount = 양

effect-gradient = 그라디언트
effect-gradient-start = 시작
effect-gradient-start_color = 시작 색상
effect-gradient-end = 끝
effect-gradient-end_color = 끝 색상
effect-gradient-shape = 모양
effect-gradient-shape-linear = 선형 그라디언트
effect-gradient-shape-radial = 방사형 그라디언트
effect-gradient-scatter = 분산
effect-gradient-amount = 양

effect-drop_shadow = 그림자
effect-drop_shadow-color = 색상
effect-drop_shadow-opacity = 불투명도
effect-drop_shadow-direction = 방향
effect-drop_shadow-distance = 거리
effect-drop_shadow-softness = 부드러움
effect-drop_shadow-only = 그림자만

effect-glow = 글로우
effect-glow-threshold = 임계값
effect-glow-radius = 반경
effect-glow-intensity = 강도
effect-glow-colors = 색상 가져올 곳
effect-glow-colors-own = 레이어 색상
effect-glow-colors-chosen = 선택한 색상
effect-glow-color = 색상
effect-glow-mode = 모드
effect-glow-mode-add = 더하기
effect-glow-mode-screen = 스크린
effect-glow-only = 글로우만

effect-mirror = 거울
effect-mirror-center = 가운데
effect-mirror-angle = 각도

effect-offset = 오프셋
effect-offset-center = 새 가운데
effect-offset-original = 원본과 혼합

effect-gradient_wipe = 그라디언트 와이프
effect-gradient_wipe-completion = 진행률
effect-gradient_wipe-softness = 부드러움
effect-gradient_wipe-invert = 밝은 곳부터
effect-gradient_wipe-map = 맵 레이어
effect-gradient_wipe-place = 맵 배치
effect-gradient_wipe-place-stretched = 레이어에 맞춰 늘이기
effect-gradient_wipe-place-in_place = 제자리에

effect-linear_wipe = 선형 와이프
effect-linear_wipe-completion = 진행률
effect-linear_wipe-angle = 방향
effect-linear_wipe-feather = 페더

effect-radial_wipe = 방사형 와이프
effect-radial_wipe-completion = 진행률
effect-radial_wipe-start = 시작 각도
effect-radial_wipe-center = 가운데
effect-radial_wipe-way = 회전 방향
effect-radial_wipe-way-clockwise = 시계 방향
effect-radial_wipe-way-counterclockwise = 시계 반대 방향
effect-radial_wipe-way-both = 양방향
effect-radial_wipe-feather = 페더

effect-motion_tile = 타일
effect-motion_tile-center = 타일 가운데
effect-motion_tile-tile_width = 타일 너비
effect-motion_tile-tile_height = 타일 높이
effect-motion_tile-output_width = 출력 너비
effect-motion_tile-output_height = 출력 높이
effect-motion_tile-mirror = 가장자리 반사
effect-motion_tile-phase = 위상
effect-motion_tile-rows = 행 이동

effect-transform = 변형
effect-transform-anchor = 기준점
effect-transform-position = 위치
effect-transform-uniform = 가로세로 고정
effect-transform-scale = 비율
effect-transform-scale_width = 너비 비율
effect-transform-skew = 기울이기
effect-transform-skew_axis = 기울이기 축
effect-transform-rotation = 회전
effect-transform-opacity = 불투명도

effect-bend = 구부리기
effect-bend-kind = 모양
effect-bend-kind-arc = 호
effect-bend-kind-arc_lower = 아래쪽 변
effect-bend-kind-arc_upper = 위쪽 변
effect-bend-kind-arch = 아치
effect-bend-kind-bulge = 통
effect-bend-kind-flag = 깃발
effect-bend-kind-wave = 안쪽 물결
effect-bend-kind-fish = 물고기
effect-bend-kind-rise = 오르막
effect-bend-kind-inflate = 부풀리기
effect-bend-kind-squeeze = 조이기
effect-bend-kind-shell_lower = 조개껍데기, 아래쪽 가장자리
effect-bend-kind-shell_upper = 조개껍데기, 위쪽 가장자리
effect-bend-axis = 구부릴 방향
effect-bend-axis-across = 너비를 따라
effect-bend-axis-down = 높이를 따라
effect-bend-bend = 구부림 강도
effect-bend-horizontal = 옆으로 기울이기
effect-bend-vertical = 뒤로 기울이기

effect-bulge = 볼록
effect-bulge-center = 가운데
effect-bulge-horizontal = 가로 반경
effect-bulge-vertical = 세로 반경
effect-bulge-amount = 양

effect-corner_pin = 모퉁이 고정
effect-corner_pin-upper_left = 왼쪽 위
effect-corner_pin-upper_right = 오른쪽 위
effect-corner_pin-lower_left = 왼쪽 아래
effect-corner_pin-lower_right = 오른쪽 아래

effect-displacement_map = 변위 맵
effect-displacement_map-map = 맵 레이어
effect-displacement_map-place = 맵 배치
effect-displacement_map-place-stretched = 레이어에 맞춰 늘이기
effect-displacement_map-place-in_place = 제자리에
effect-displacement_map-horizontal_by = 가로 기준
effect-displacement_map-horizontal_by-red = 빨강
effect-displacement_map-horizontal_by-green = 녹색
effect-displacement_map-horizontal_by-blue = 파랑
effect-displacement_map-horizontal_by-alpha = 알파
effect-displacement_map-horizontal_by-luminance = 휘도
effect-displacement_map-horizontal_by-lightness = 밝기
effect-displacement_map-horizontal_by-saturation = 채도
effect-displacement_map-horizontal_by-hue = 색조
effect-displacement_map-horizontal_by-off = 꺼짐
effect-displacement_map-horizontal = 가로 최대
effect-displacement_map-vertical_by = 세로 기준
effect-displacement_map-vertical_by-red = 빨강
effect-displacement_map-vertical_by-green = 녹색
effect-displacement_map-vertical_by-blue = 파랑
effect-displacement_map-vertical_by-alpha = 알파
effect-displacement_map-vertical_by-luminance = 휘도
effect-displacement_map-vertical_by-lightness = 밝기
effect-displacement_map-vertical_by-saturation = 채도
effect-displacement_map-vertical_by-hue = 색조
effect-displacement_map-vertical_by-off = 꺼짐
effect-displacement_map-vertical = 세로 최대
effect-displacement_map-wrap = 가장자리 넘기기

effect-lens_distortion = 렌즈 왜곡
effect-lens_distortion-field_of_view = 화각
effect-lens_distortion-reverse = 직선으로 펴기
effect-lens_distortion-along = 측정 방향
effect-lens_distortion-along-width = 너비
effect-lens_distortion-along-height = 높이
effect-lens_distortion-along-diagonal = 대각선
effect-lens_distortion-center = 가운데

effect-enlarge = 디테일을 살려 확대
effect-enlarge-center = 중심
effect-enlarge-scale = 비율
effect-enlarge-detail = 디테일
effect-enlarge-noise = 노이즈 제거

effect-reshape = 윤곽 바꾸기
effect-reshape-first = 첫 번째 윤곽
effect-reshape-second = 두 번째 윤곽
effect-reshape-limit = 경계
effect-reshape-amount = 양
effect-reshape-shift = 윤곽을 따라 이동

effect-smear = 문지르기
effect-smear-part = 부분
effect-smear-way = 경로
effect-smear-amount = 양
effect-smear-reach = 범위
effect-smear-turn = 회전
effect-smear-size = 끝 크기

effect-magnify = 돋보기
effect-magnify-center = 가운데
effect-magnify-magnification = 확대율
effect-magnify-size = 크기
effect-magnify-link = 배율에 따라 커짐
effect-magnify-link-none = 없음
effect-magnify-link-size = 크기
effect-magnify-link-size_and_feather = 크기와 페더
effect-magnify-shape = 모양
effect-magnify-shape-circle = 원
effect-magnify-shape-square = 정사각형
effect-magnify-feather = 페더
effect-magnify-opacity = 불투명도
effect-magnify-blend = 혼합 모드
effect-magnify-blend-normal = 표준
effect-magnify-blend-darken = 어둡게 하기
effect-magnify-blend-multiply = 곱하기
effect-magnify-blend-color_burn = 색상 번
effect-magnify-blend-linear_burn = 선형 번
effect-magnify-blend-darker_color = 더 어두운 색상
effect-magnify-blend-add = 더하기
effect-magnify-blend-lighten = 밝게 하기
effect-magnify-blend-screen = 스크린
effect-magnify-blend-color_dodge = 색상 닷지
effect-magnify-blend-lighter_color = 더 밝은 색상
effect-magnify-blend-overlay = 오버레이
effect-magnify-blend-soft_light = 소프트 라이트
effect-magnify-blend-hard_light = 하드 라이트
effect-magnify-blend-linear_light = 선형 라이트
effect-magnify-blend-vivid_light = 선명한 라이트
effect-magnify-blend-pin_light = 핀 라이트
effect-magnify-blend-hard_mix = 하드 혼합
effect-magnify-blend-difference = 차이
effect-magnify-blend-exclusion = 제외
effect-magnify-blend-subtract = 빼기
effect-magnify-blend-divide = 나누기
effect-magnify-blend-hue = 색조
effect-magnify-blend-saturation = 채도
effect-magnify-blend-color = 색상
effect-magnify-blend-luminosity = 광도

effect-polar = 극좌표
effect-polar-kind = 변환
effect-polar-kind-to_disc = 레이어를 원판으로
effect-polar-kind-to_flat = 원판을 레이어로
effect-polar-amount = 양

effect-ripple = 물결
effect-ripple-center = 가운데
effect-ripple-radius = 반경
effect-ripple-kind = 유형
effect-ripple-kind-straight = 곧게
effect-ripple-kind-round = 소용돌이와 함께
effect-ripple-width = 파형 너비
effect-ripple-height = 파형 높이
effect-ripple-phase = 위상

# For film from a camera that takes a picture row by row: what moves leans over.
effect-rolling_shutter = 롤링 셔터 보정
effect-rolling_shutter-rate = 첫 행에서 마지막 행까지의 시간
effect-rolling_shutter-scan = 마지막 행의 위치
effect-rolling_shutter-scan-down = 아래
effect-rolling_shutter-scan-up = 위
effect-rolling_shutter-scan-right = 오른쪽
effect-rolling_shutter-scan-left = 왼쪽
effect-rolling_shutter-method = 보정 기준
effect-rolling_shutter-method-camera = 카메라 움직임
effect-rolling_shutter-method-pixels = 각 픽셀의 움직임
effect-rolling_shutter-fill = 가장자리 채우기

effect-spherize = 구형화
effect-spherize-center = 가운데
effect-spherize-radius = 반경
effect-spherize-amount = 양

effect-turbulent_displace = 난류 변위
effect-turbulent_displace-kind = 유형
effect-turbulent_displace-kind-turbulent = 난류
effect-turbulent_displace-kind-twist = 비틀림
effect-turbulent_displace-kind-bulge = 볼록
effect-turbulent_displace-kind-horizontal = 가로
effect-turbulent_displace-kind-vertical = 세로
effect-turbulent_displace-amount = 양
effect-turbulent_displace-size = 크기
effect-turbulent_displace-offset = 오프셋
effect-turbulent_displace-complexity = 복잡도
effect-turbulent_displace-evolution = 전개
effect-turbulent_displace-seed = 임의 시드
effect-turbulent_displace-pin = 고정할 가장자리
effect-turbulent_displace-pin-none = 없음
effect-turbulent_displace-pin-all = 모두
effect-turbulent_displace-pin-sides = 왼쪽과 오른쪽
effect-turbulent_displace-pin-top_bottom = 위와 아래
effect-turbulent_displace-pin-left = 왼쪽
effect-turbulent_displace-pin-top = 위
effect-turbulent_displace-pin-right = 오른쪽
effect-turbulent_displace-pin-bottom = 아래

effect-twirl = 소용돌이
effect-twirl-center = 가운데
effect-twirl-radius = 반경
effect-twirl-angle = 각도

effect-wave = 파형
effect-wave-kind = 유형
effect-wave-kind-sine = 사인
effect-wave-kind-triangle = 삼각형
effect-wave-kind-square = 사각형
effect-wave-kind-sawtooth = 톱니
effect-wave-kind-circles = 반원
effect-wave-kind-noise = 무작위
effect-wave-height = 파형 높이
effect-wave-width = 파형 너비
effect-wave-direction = 방향
effect-wave-phase = 위상
effect-wave-pin = 고정할 가장자리
effect-wave-pin-none = 없음
effect-wave-pin-all = 모두
effect-wave-pin-sides = 왼쪽과 오른쪽
effect-wave-pin-top_bottom = 위와 아래
effect-wave-pin-left = 왼쪽
effect-wave-pin-top = 위
effect-wave-pin-right = 오른쪽
effect-wave-pin-bottom = 아래

effect-beam = 광선
effect-beam-start = 시작
effect-beam-end = 끝
effect-beam-length = 길이
effect-beam-time = 시간
effect-beam-start_width = 시작 두께
effect-beam-end_width = 끝 두께
effect-beam-softness = 부드러움
effect-beam-inside = 안쪽 색상
effect-beam-outside = 가장자리 색상
effect-beam-blend = 그리기
effect-beam-blend-over = 레이어 위에
effect-beam-blend-inside = 레이어가 있는 곳에만
effect-beam-blend-alone = 레이어 없이
effect-beam-amount = 양

effect-cells = 셀
effect-cells-kind = 유형
effect-cells-kind-bubbles = 거품
effect-cells-kind-borders = 경계
effect-cells-kind-plates = 판
effect-cells-size = 크기
effect-cells-offset = 오프셋
effect-cells-disorder = 무질서
effect-cells-contrast = 대비
effect-cells-invert = 반전
effect-cells-evolution = 전개
effect-cells-seed = 임의 시드
effect-cells-dark = 어두운 색상
effect-cells-bright = 밝은 색상
effect-cells-blend = 그리기
effect-cells-blend-over = 레이어 위에
effect-cells-blend-inside = 레이어가 있는 곳에만
effect-cells-blend-alone = 레이어 없이
effect-cells-amount = 양

effect-checkerboard = 체커보드
effect-checkerboard-anchor = 기준점
effect-checkerboard-width = 칸 너비
effect-checkerboard-height = 칸 높이
effect-checkerboard-color = 색상
effect-checkerboard-blend = 그리기
effect-checkerboard-blend-over = 레이어 위에
effect-checkerboard-blend-inside = 레이어가 있는 곳에만
effect-checkerboard-blend-alone = 레이어 없이
effect-checkerboard-amount = 양

effect-ellipse = 타원
effect-ellipse-center = 가운데
effect-ellipse-width = 너비
effect-ellipse-height = 높이
effect-ellipse-thickness = 고리 두께
effect-ellipse-feather = 페더
effect-ellipse-invert = 반전
effect-ellipse-color = 색상
effect-ellipse-blend = 그리기
effect-ellipse-blend-over = 레이어 위에
effect-ellipse-blend-inside = 레이어가 있는 곳에만
effect-ellipse-blend-alone = 레이어 없이
effect-ellipse-amount = 양

effect-grid = 격자
effect-grid-anchor = 기준점
effect-grid-width = 칸 너비
effect-grid-height = 칸 높이
effect-grid-border = 선 두께
effect-grid-color = 색상
effect-grid-blend = 그리기
effect-grid-blend-over = 레이어 위에
effect-grid-blend-inside = 레이어가 있는 곳에만
effect-grid-blend-alone = 레이어 없이
effect-grid-amount = 양

effect-lens_flare = 렌즈 플레어
effect-lens_flare-light = 광원
effect-lens_flare-size = 크기
effect-lens_flare-brightness = 밝기
effect-lens_flare-color = 색상
effect-lens_flare-rays = 빛줄기
effect-lens_flare-turn = 빛줄기 회전
effect-lens_flare-ghosts = 반사
effect-lens_flare-blend = 모드
effect-lens_flare-blend-add = 더하기
effect-lens_flare-blend-screen = 스크린
effect-lens_flare-blend-alone = 레이어 없이

effect-lightning = 번개
effect-lightning-start = 시작
effect-lightning-end = 끝
effect-lightning-amplitude = 진폭
effect-lightning-detail = 세부
effect-lightning-branches = 가지
effect-lightning-width = 선 두께
effect-lightning-glow = 글로우 반경
effect-lightning-core = 중심 색상
effect-lightning-color = 글로우 색상
effect-lightning-evolution = 전개
effect-lightning-seed = 임의 시드
effect-lightning-blend = 그리기
effect-lightning-blend-over = 레이어 위에
effect-lightning-blend-inside = 레이어가 있는 곳에만
effect-lightning-blend-alone = 레이어 없이
effect-lightning-amount = 양

effect-mask_stroke = 마스크 선
effect-mask_stroke-mask = 마스크
effect-mask_stroke-in_turn = 마스크를 차례로
effect-mask_stroke-color = 색상
effect-mask_stroke-width = 두께
effect-mask_stroke-softness = 부드러움
effect-mask_stroke-spacing = 점 간격
effect-mask_stroke-start = 시작
effect-mask_stroke-end = 끝
effect-mask_stroke-blend = 그리기
effect-mask_stroke-blend-over = 레이어 위에
effect-mask_stroke-blend-inside = 레이어가 있는 곳에만
effect-mask_stroke-blend-alone = 레이어 없이
effect-mask_stroke-blend-reveal = 레이어를 드러냄
effect-mask_stroke-amount = 양

# Sound as a picture: how strong each pitch is, and the wave.
effect-sound_spectrum = 소리 스펙트럼
effect-sound_spectrum-sound = 소리 레이어
effect-sound_spectrum-channel = 채널
effect-sound_spectrum-channel-both = 둘 다
effect-sound_spectrum-channel-left = 왼쪽
effect-sound_spectrum-channel-right = 오른쪽
effect-sound_spectrum-start = 시작
effect-sound_spectrum-end = 끝
effect-sound_spectrum-form = 모양
effect-sound_spectrum-form-line = 직선
effect-sound_spectrum-form-circle = 시작점을 중심으로 한 원
effect-sound_spectrum-form-mask = 마스크를 따라
effect-sound_spectrum-mask = 마스크
effect-sound_spectrum-style = 스타일
effect-sound_spectrum-style-bars = 막대
effect-sound_spectrum-style-line = 선
effect-sound_spectrum-style-dots = 점
effect-sound_spectrum-side = 그리는 쪽
effect-sound_spectrum-side-both = 양쪽
effect-sound_spectrum-side-above = 위쪽
effect-sound_spectrum-side-below = 아래쪽
effect-sound_spectrum-bars = 막대 수
effect-sound_spectrum-low = 최저 주파수, Hz
effect-sound_spectrum-high = 최고 주파수, Hz
effect-sound_spectrum-scale = 주파수 배치
effect-sound_spectrum-scale-octaves = 옥타브 단위
effect-sound_spectrum-scale-hertz = 헤르츠로 균등하게
effect-sound_spectrum-range = 가장 작은 레벨, 최대보다 낮은 dB
effect-sound_spectrum-window = 평균 구간, ms
effect-sound_spectrum-height = 높이
effect-sound_spectrum-thickness = 두께
effect-sound_spectrum-softness = 부드러움
effect-sound_spectrum-color = 색상
effect-sound_spectrum-blend = 그리기
effect-sound_spectrum-blend-over = 레이어 위에
effect-sound_spectrum-blend-inside = 레이어가 있는 곳에만
effect-sound_spectrum-blend-alone = 레이어 없이
effect-sound_spectrum-amount = 양
effect-sound_spectrum-color_end = 최대 높이에서의 색상

effect-sound_wave = 소리 파형
effect-sound_wave-sound = 소리 레이어
effect-sound_wave-channel = 채널
effect-sound_wave-channel-both = 둘 다
effect-sound_wave-channel-left = 왼쪽
effect-sound_wave-channel-right = 오른쪽
effect-sound_wave-start = 시작
effect-sound_wave-end = 끝
effect-sound_wave-form = 모양
effect-sound_wave-form-line = 직선
effect-sound_wave-form-circle = 시작점을 중심으로 한 원
effect-sound_wave-form-mask = 마스크를 따라
effect-sound_wave-mask = 마스크
effect-sound_wave-style = 스타일
effect-sound_wave-style-bars = 막대
effect-sound_wave-style-line = 선
effect-sound_wave-style-dots = 점
effect-sound_wave-points = 점 수
effect-sound_wave-window = 표시 길이, ms
effect-sound_wave-height = 높이
effect-sound_wave-thickness = 두께
effect-sound_wave-softness = 부드러움
effect-sound_wave-color = 색상
effect-sound_wave-blend = 그리기
effect-sound_wave-blend-over = 레이어 위에
effect-sound_wave-blend-inside = 레이어가 있는 곳에만
effect-sound_wave-blend-alone = 레이어 없이
effect-sound_wave-amount = 양

effect-color_key = 색상 키
effect-color_key-color = 색상
effect-color_key-tolerance = 허용 범위
effect-color_key-softness = 부드러움
effect-color_key-invert = 이 색상만
effect-color_key-shift = 가장자리 이동
effect-color_key-edge_softness = 가장자리 부드러움
effect-color_key-sides = 끝은 그대로
effect-color_key-view = 표시
effect-color_key-view-result = 결과
effect-color_key-view-matte = 남는 부분

effect-cryptomatte = 오브젝트에서 매트
effect-cryptomatte-layer = 오브젝트가 있는 레이어(없음: 자신)
effect-cryptomatte-group = 그룹
effect-cryptomatte-objects = 오브젝트
effect-cryptomatte-invert = 반전
effect-cryptomatte-view = 표시
effect-cryptomatte-view-result = 결과
effect-cryptomatte-view-matte = 남는 부분
effect-cryptomatte-view-colours = 모든 오브젝트를 색으로

effect-difference_key = 차이 키
effect-difference_key-map = 비교 대상
effect-difference_key-place = 레이어 배치
effect-difference_key-place-stretched = 레이어에 맞춰 늘이기
effect-difference_key-place-in_place = 제자리에
effect-difference_key-tolerance = 허용 범위
effect-difference_key-softness = 부드러움
effect-difference_key-invert = 같은 곳 남기기
effect-difference_key-shift = 가장자리 이동
effect-difference_key-edge_softness = 가장자리 부드러움
effect-difference_key-sides = 끝은 그대로
effect-difference_key-view = 표시
effect-difference_key-view-result = 결과
effect-difference_key-view-matte = 남는 부분

effect-luma_key = 밝기 키
effect-luma_key-channel = 기준
effect-luma_key-channel-lightness = 밝기
effect-luma_key-channel-red = 빨강
effect-luma_key-channel-green = 녹색
effect-luma_key-channel-blue = 파랑
effect-luma_key-low = 남길 하한
effect-luma_key-low_softness = 하한 부드러움
effect-luma_key-high = 남길 상한
effect-luma_key-high_softness = 상한 부드러움
effect-luma_key-invert = 반전
effect-luma_key-shift = 가장자리 이동
effect-luma_key-edge_softness = 가장자리 부드러움
effect-luma_key-sides = 끝은 그대로
effect-luma_key-view = 표시
effect-luma_key-view-result = 결과
effect-luma_key-view-matte = 남는 부분

effect-range_key = 색상 범위 키
effect-range_key-hue = 색조
effect-range_key-hue_width = 색조 범위
effect-range_key-saturation_low = 채도 하한
effect-range_key-saturation_high = 채도 상한
effect-range_key-brightness_low = 밝기 하한
effect-range_key-brightness_high = 밝기 상한
effect-range_key-softness = 부드러움
effect-range_key-invert = 이 범위만
effect-range_key-shift = 가장자리 이동
effect-range_key-edge_softness = 가장자리 부드러움
effect-range_key-sides = 끝은 그대로
effect-range_key-view = 표시
effect-range_key-view-result = 결과
effect-range_key-view-matte = 남는 부분

effect-screen_key = 그린 스크린 키
effect-screen_key-color = 배경 색상
effect-screen_key-protect = 다른 색 보호
effect-screen_key-gain = 세기
effect-screen_key-edge = 가장자리 폭
effect-screen_key-clip_black = 투명 상한
effect-screen_key-clip_white = 불투명 하한
effect-screen_key-shift = 가장자리 이동
effect-screen_key-edge_softness = 가장자리 부드러움
effect-screen_key-sides = 끝은 그대로
effect-screen_key-view = 표시
effect-screen_key-view-result = 결과
effect-screen_key-view-matte = 남는 부분

effect-spill = 스필 제거
effect-spill-color = 배경 색상
effect-spill-amount = 양
effect-spill-protect = 다른 색 보호
effect-spill-keep_light = 광도 유지
effect-spill-tint = 빛의 색상

effect-fractal_noise = 프랙탈 노이즈
effect-fractal_noise-kind = 유형
effect-fractal_noise-kind-basic = 기본
effect-fractal_noise-kind-turbulent = 난류
effect-fractal_noise-kind-ridged = 능선
effect-fractal_noise-invert = 반전
effect-fractal_noise-contrast = 대비
effect-fractal_noise-brightness = 밝기
effect-fractal_noise-size = 크기
effect-fractal_noise-stretch = 늘이기
effect-fractal_noise-rotation = 회전
effect-fractal_noise-offset = 오프셋
effect-fractal_noise-complexity = 복잡도
effect-fractal_noise-influence = 세부 강도
effect-fractal_noise-detail = 세부 크기
effect-fractal_noise-evolution = 전개
effect-fractal_noise-cycle = 반복(회전수)
effect-fractal_noise-seed = 임의 시드
effect-fractal_noise-amount = 양

effect-dust_and_scratches = 먼지 및 긁힘
effect-dust_and_scratches-radius = 반경
effect-dust_and_scratches-threshold = 임계값

effect-grain = 그레인 추가
effect-grain-amount = 양
effect-grain-size = 크기
effect-grain-color = 색상
effect-grain-shadows = 어두운 영역
effect-grain-midtones = 중간 영역
effect-grain-highlights = 밝은 영역
effect-grain-moves = 프레임마다 새로
effect-grain-seed = 임의 시드

effect-match_grain = 그레인 맞추기
effect-match_grain-like = 기준 레이어
effect-match_grain-place = 위치
effect-match_grain-place-stretched = 레이어에 맞춰 늘이기
effect-match_grain-place-in_place = 컴포지션에서의 위치 그대로
effect-match_grain-amount = 양
effect-match_grain-color = 색상
effect-match_grain-moves = 프레임마다 새로
effect-match_grain-seed = 임의 시드

effect-median = 중간값
effect-median-radius = 반경
effect-median-alpha = 알파에도 적용

effect-noise = 노이즈
effect-noise-amount = 양
effect-noise-kind = 유형
effect-noise-kind-even = 균일
effect-noise-kind-bell = 가우시안
effect-noise-color = 색상
effect-noise-moves = 프레임마다 새로
effect-noise-seed = 임의 시드

effect-remove_grain = 그레인 제거
effect-remove_grain-amount = 밝기 그레인
effect-remove_grain-color = 색상 그레인
effect-remove_grain-frames = 앞뒤 프레임 사용
effect-remove_grain-view = 표시
effect-remove_grain-view-result = 결과
effect-remove_grain-view-grain = 제거되는 부분

effects-no-layer = 없음
effects-no-objects = 파일에 오브젝트 없음
effects-this-layer = 이 레이어
effects-all-masks = 모든 마스크
effects-no-mask = 마스크 없음
effects-no-masks = 아직 마스크 없음
effects-mask-gone = 삭제된 마스크
effects-is-on = 켜짐
effects-off = 꺼짐
effects-names-hint = 한 줄에 하나씩

effect-angle_control = 각도 컨트롤
effect-angle_control-angle = 각도

effect-checkbox_control = 체크박스 컨트롤
effect-checkbox_control-checkbox = 체크박스

effect-color_control = 색상 컨트롤
effect-color_control-color = 색상

effect-dropdown_menu_control = 메뉴 컨트롤
effect-dropdown_menu_control-menu = 메뉴
effect-dropdown_menu_control-items = 항목

effect-layer_control = 레이어 컨트롤
effect-layer_control-layer = 레이어

effect-point_control = 점 컨트롤
effect-point_control-point = 점

effect-slider_control = 슬라이더 컨트롤
effect-slider_control-slider = 슬라이더

effect-channels = 채널 바꾸기
effect-channels-red = 빨강 출처
effect-channels-red-red = 빨강
effect-channels-red-green = 녹색
effect-channels-red-blue = 파랑
effect-channels-red-alpha = 불투명도
effect-channels-red-lightness = 밝기
effect-channels-red-other_red = 다른 레이어의 빨강
effect-channels-red-other_green = 다른 레이어의 녹색
effect-channels-red-other_blue = 다른 레이어의 파랑
effect-channels-red-other_alpha = 다른 레이어의 불투명도
effect-channels-red-other_lightness = 다른 레이어의 밝기
effect-channels-red-full = 최대
effect-channels-red-none = 비움
effect-channels-green = 녹색 출처
effect-channels-green-red = 빨강
effect-channels-green-green = 녹색
effect-channels-green-blue = 파랑
effect-channels-green-alpha = 불투명도
effect-channels-green-lightness = 밝기
effect-channels-green-other_red = 다른 레이어의 빨강
effect-channels-green-other_green = 다른 레이어의 녹색
effect-channels-green-other_blue = 다른 레이어의 파랑
effect-channels-green-other_alpha = 다른 레이어의 불투명도
effect-channels-green-other_lightness = 다른 레이어의 밝기
effect-channels-green-full = 최대
effect-channels-green-none = 비움
effect-channels-blue = 파랑 출처
effect-channels-blue-red = 빨강
effect-channels-blue-green = 녹색
effect-channels-blue-blue = 파랑
effect-channels-blue-alpha = 불투명도
effect-channels-blue-lightness = 밝기
effect-channels-blue-other_red = 다른 레이어의 빨강
effect-channels-blue-other_green = 다른 레이어의 녹색
effect-channels-blue-other_blue = 다른 레이어의 파랑
effect-channels-blue-other_alpha = 다른 레이어의 불투명도
effect-channels-blue-other_lightness = 다른 레이어의 밝기
effect-channels-blue-full = 최대
effect-channels-blue-none = 비움
effect-channels-alpha = 불투명도 출처
effect-channels-alpha-red = 빨강
effect-channels-alpha-green = 녹색
effect-channels-alpha-blue = 파랑
effect-channels-alpha-alpha = 불투명도
effect-channels-alpha-lightness = 밝기
effect-channels-alpha-other_red = 다른 레이어의 빨강
effect-channels-alpha-other_green = 다른 레이어의 녹색
effect-channels-alpha-other_blue = 다른 레이어의 파랑
effect-channels-alpha-other_alpha = 다른 레이어의 불투명도
effect-channels-alpha-other_lightness = 다른 레이어의 밝기
effect-channels-alpha-full = 최대
effect-channels-alpha-none = 비움
effect-channels-map = 다른 레이어
effect-channels-place = 레이어 배치
effect-channels-place-stretched = 레이어에 맞춰 늘이기
effect-channels-place-in_place = 제자리에

effect-channel_space = 채널을 색조나 밝기로
effect-channel_space-space = 채널 변환
effect-channel_space-space-hsl = 색조, 채도, 광도
effect-channel_space-space-hsv = 색조, 채도, 명도
effect-channel_space-space-yuv = YUV
effect-channel_space-back = 빨강, 초록, 파랑으로 되돌리기

effect-invert = 색상 반전
effect-invert-channel = 채널
effect-invert-channel-rgb = 모든 색상
effect-invert-channel-red = 빨강
effect-invert-channel-green = 녹색
effect-invert-channel-blue = 파랑
effect-invert-channel-alpha = 불투명도
effect-invert-channel-lightness = 밝기
effect-invert-amount = 양

effect-layer_matte = 레이어에서 매트
effect-layer_matte-map = 레이어(없음: 자신)
effect-layer_matte-place = 레이어 배치
effect-layer_matte-place-stretched = 레이어에 맞춰 늘이기
effect-layer_matte-place-in_place = 제자리에
effect-layer_matte-channel = 매트 기준
effect-layer_matte-channel-alpha = 불투명도
effect-layer_matte-channel-lightness = 밝기
effect-layer_matte-channel-red = 빨강
effect-layer_matte-channel-green = 녹색
effect-layer_matte-channel-blue = 파랑
effect-layer_matte-invert = 반대로
effect-layer_matte-keep_own = 투명한 곳 유지

effect-unmult = 검정 제거
effect-unmult-black = 검정 상한

effect-matte_clean = 매트 정리
effect-matte_clean-clip_black = 투명 상한
effect-matte_clean-clip_white = 불투명 하한
effect-matte_clean-specks = 지울 점 크기
effect-matte_clean-holes = 메울 구멍 크기
effect-matte_clean-view = 표시
effect-matte_clean-view-result = 결과
effect-matte_clean-view-matte = 매트

effect-matte_edge = 매트 가장자리
effect-matte_edge-shift = 가장자리 이동
effect-matte_edge-softness = 부드러움
effect-matte_edge-second_shift = 다시 이동
effect-matte_edge-sides = 끝은 그대로
effect-matte_edge-view = 표시
effect-matte_edge-view-result = 결과
effect-matte_edge-view-matte = 매트

effect-matte_steady = 매트 안정화
effect-matte_steady-frames = 앞뒤 프레임 수
effect-matte_steady-amount = 양
effect-matte_steady-limit = 최대 떨림
effect-matte_steady-view = 표시
effect-matte_steady-view-result = 결과
effect-matte_steady-view-matte = 매트

# Echoes come after the layer, or before it if the seconds are negative.
effect-echo = 에코
effect-echo-delay = 간격(초)
effect-echo-count = 에코 수
effect-echo-strength = 첫 에코 세기
effect-echo-fade = 감쇠
effect-echo-mode = 겹치는 방식
effect-echo-mode-behind = 레이어 뒤에
effect-echo-mode-in_front = 레이어 앞에
effect-echo-mode-add = 더하기
effect-echo-mode-screen = 스크린
effect-echo-mode-lighter = 더 밝은 쪽
effect-echo-mode-darker = 더 어두운 쪽
effect-echo-mode-average = 평균

# Choppy movement: fewer pictures a second than the composition has.
# For film that was shot with a short exposure, or drawn.
effect-motion_trail = 화면에서 얻은 동작 흐림
effect-motion_trail-shutter = 셔터 각도

effect-posterize_time = 끊기는 움직임
effect-posterize_time-rate = 화면 수/초

effect-time_displacement = 시간 변위
effect-time_displacement-map = 맵 레이어(없음: 자신)
effect-time_displacement-place = 맵 배치
effect-time_displacement-place-stretched = 레이어에 맞춰 늘이기
effect-time_displacement-place-in_place = 제자리에
effect-time_displacement-time = 흑백의 초
effect-time_displacement-steps = 시점 수/초
effect-time_displacement-mix = 시점 사이 섞기
