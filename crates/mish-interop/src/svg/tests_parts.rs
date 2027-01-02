// SPDX-License-Identifier: GPL-3.0-only
//! Text, pictures, masks, filters and patterns.
use super::tests::{left_out, numbers, put};
use super::*;
use mish_core::layer::MatteMode;
use mish_core::property::path as prop;

#[test]
fn text_is_a_layer_where_it_lies_the_same() {
    let d = put(
        r##"<g font-family="IBM Plex Sans" font-size="20" fill="#000">
        <text id="lines" x="10" y="30"><tspan x="10">one</tspan><tspan x="10" dy="24">two</tspan></text>
        <text x="100" y="30" text-anchor="middle">a <tspan fill="#f00" font-weight="600">red</tspan> word</text>
        <text id="far" x="10 40 70" y="80">abc</text></g>"##,
    );
    assert!(d.left_out.is_empty(), "{:?}", d.left_out);
    let texts: Vec<(&str, &str)> = d
        .layers
        .iter()
        .map(|l| match &l.kind {
            Kind::Text { text, .. } => (l.name.as_str(), text.as_str()),
            k => panic!("{k:?} and no text"),
        })
        .collect();
    assert_eq!(
        texts,
        [
            ("far – c", "c"),
            ("far – b", "b"),
            ("far – a", "a"),
            ("a red word", "a red word"),
            ("lines", "one\ntwo"),
        ]
    );
    let said = |l: &Drawn, name: &str| {
        let p = l.props.get(&prop(&[props::TEXT, name]));
        p.unwrap_or_else(|| panic!("no {name}")).value.clone()
    };
    let lines = &d.layers[4];
    assert_eq!(said(lines, props::LEADING), Value::Scalar(24.0));
    assert_eq!(said(lines, props::FONT_SIZE), Value::Scalar(20.0));
    let word = &d.layers[3];
    assert_eq!(said(word, props::JUSTIFY), Value::Enum(1));
    let Kind::Text { letters, .. } = &word.kind else {
        unreachable!()
    };
    assert!(!letters.is_empty(), "three letters have their own look");
}

#[test]
fn pictures_are_given_out_once_and_lie_right() {
    // A dot of one pixel.
    const DOT: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";
    let d = put(&format!(
        r#"<image id="a" x="10" y="20" width="30" height="30" xlink:href="{DOT}"/>
        <image id="b" width="10" height="10" transform="skewX(30)" xlink:href="{DOT}"/>
        <image id="c" width="10" height="10" xlink:href="file:///etc/hosts"/>"#
    ));
    assert_eq!(left_out(&d), [(What::Picture, 1)]);
    assert_eq!(d.pictures.len(), 1, "the same bytes are one file");
    assert_eq!(d.pictures[0].kind, "png");
    let a = d.layers.iter().find(|l| l.name == "a").expect("a");
    assert_eq!(a.kind, Kind::Picture(d.pictures[0].id));
    // What leans hangs on a holder, as no layer leans by itself.
    let b = d
        .layers
        .iter()
        .find(|l| matches!(l.kind, Kind::Picture(_)) && l.name == "b");
    let holder = b.expect("b").holder.expect("a holder");
    let holder = d
        .layers
        .iter()
        .find(|l| l.id == holder)
        .expect("it is there");
    assert_eq!(holder.kind, Kind::Holder);
}

#[test]
fn pictures_are_written_beside_the_file_and_nothing_is_overwritten() {
    let dir = std::env::temp_dir().join(format!("mish-svg-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a folder");
    let mut d = put(r#"<rect width="5" height="5"/>"#);
    let data: std::sync::Arc<Vec<u8>> = std::sync::Arc::new(vec![1, 2, 3]);
    let one = |id, data| Picture {
        id: Id(id),
        name: "p".to_owned(),
        kind: "png",
        data,
    };
    d.pictures = vec![one(50, data.clone()), one(51, std::sync::Arc::new(vec![4]))];
    let file = dir.join("logo.svg");
    let first: Vec<_> = d
        .save_pictures(&file)
        .into_iter()
        .map(|p| p.expect("writes"))
        .collect();
    let in_folder = |n: &str| dir.join("logo-pictures").join(n);
    assert_eq!(first, [in_folder("1.png"), in_folder("2.png")]);
    // Again: the same files.
    let again: Vec<_> = d
        .save_pictures(&file)
        .into_iter()
        .map(|p| p.expect("writes"))
        .collect();
    assert_eq!(again, first);
    // Something else of somebody has the name.
    std::fs::write(&first[0], b"theirs").expect("writes");
    let next: Vec<_> = d
        .save_pictures(&file)
        .into_iter()
        .map(|p| p.expect("writes"))
        .collect();
    assert_eq!(std::fs::read(&first[0]).expect("reads"), b"theirs");
    assert_eq!(std::fs::read(&next[0]).expect("reads"), [1, 2, 3]);
    std::fs::remove_dir_all(&dir).expect("cleans up");
}

#[test]
fn a_mask_is_a_hidden_layer_and_an_even_one_is_opacity() {
    let d = put(
        r##"<mask id="m"><circle cx="20" cy="20" r="9" fill="#fff"/></mask>
        <rect id="r" width="40" height="40" mask="url(#m)"/>"##,
    );
    assert!(d.left_out.is_empty());
    let [cut, r] = d.layers.as_slice() else {
        panic!("two layers, not {}", d.layers.len())
    };
    let matte = r.matte.expect("a matte");
    assert_eq!(
        (matte.layer, matte.mode, cut.seen),
        (cut.id, MatteMode::Luma, false)
    );
    // As cairo writes a group of a half.
    let d = put(
        r##"<filter id="w" x="0%" y="0%" width="100%" height="100%"><feColorMatrix color-interpolation-filters="sRGB" values="0 0 0 0 1 0 0 0 0 1 0 0 0 0 1 0 0 0 1 0"/></filter>
        <mask id="m"><g filter="url(#w)"><rect x="-20" y="-10" width="240" height="120" fill-opacity="0.5"/></g></mask>
        <g mask="url(#m)"><rect width="40" height="40"/><circle r="40" fill="red"/></g>"##,
    );
    assert!(d.left_out.is_empty());
    assert_eq!(d.layers.len(), 1);
    assert!((d.layers[0].opacity - 0.5).abs() < 0.01 && d.layers[0].matte.is_none());
}

#[test]
fn a_shadow_and_a_blur_are_the_effects() {
    let d = put(
        r##"<filter id="s" x="-1" y="-1" width="3" height="3" color-interpolation-filters="sRGB"><feDropShadow dx="3" dy="4" stdDeviation="2" flood-color="#f00" flood-opacity="0.5"/></filter>
        <filter id="b" x="-1" y="-1" width="3" height="3"><feGaussianBlur stdDeviation="6 0"/></filter>
        <rect id="shaded" x="50" y="40" width="40" height="20" filter="url(#s)"/>
        <rect id="blurred" x="120" y="40" width="40" height="20" filter="url(#b)"/>"##,
    );
    assert!(d.left_out.is_empty());
    let of = |i: usize| {
        let l: &Drawn = &d.layers[i];
        let e = &l.effects[0];
        let get = move |name: &str| {
            let p = l.props.get(&Effect::prop(e.id, name));
            p.unwrap_or_else(|| panic!("no {name}")).value.clone()
        };
        (e.kind.clone(), get)
    };
    let (kind, blur) = of(0);
    assert_eq!(kind, "gaussian_blur");
    assert_eq!(d.layers[0].effects.len(), 1, "nothing to blur down");
    assert_eq!(blur("radius"), Value::Scalar(18.0));
    assert_eq!(blur("directions"), Value::Enum(1));
    let (kind, shadow) = of(1);
    assert_eq!(kind, "drop_shadow");
    assert_eq!(shadow("distance"), Value::Scalar(5.0));
    assert_eq!(shadow("softness"), Value::Scalar(6.0));
    assert_eq!(shadow("opacity"), Value::Scalar(50.0));
    let Value::Scalar(turn) = shadow("direction") else {
        panic!("an angle")
    };
    assert!((turn - 143.13).abs() < 0.01, "clockwise from above: {turn}");
}

#[test]
fn a_pattern_of_shapes_is_copied_and_another_is_tiled() {
    let d = put(
        r##"<pattern id="p" width="10" height="10" patternUnits="userSpaceOnUse"><circle cx="5" cy="5" r="3"/></pattern>
        <rect id="dotted" width="40" height="30" fill="url(#p)"/>"##,
    );
    assert!(d.left_out.is_empty() && d.sheets.is_empty());
    let l = &d.layers[0];
    let copies: Vec<f64> = l
        .shapes
        .iter()
        .flat_map(|s| s.walk())
        .filter(|s| matches!(s.kind, ShapeKind::Repeat { .. }))
        .map(|s| numbers(l, s, props::COPIES)[0])
        .collect();
    assert_eq!(copies, [4.0, 3.0]);
    assert_eq!(l.masks.len(), 1, "cut by the figure");
    // What goes beyond the tile is cut there, which copies of shapes cannot be.
    let d = put(
        r##"<pattern id="p" width="10" height="10" patternUnits="userSpaceOnUse"><circle cx="0" cy="5" r="3"/></pattern>
        <rect id="dotted" width="40" height="30" fill="url(#p)"/>"##,
    );
    assert!(d.left_out.is_empty());
    assert_eq!(d.sheets.len(), 1);
    assert_eq!(d.sheets[0].size, [10, 10]);
    let [figure, tiles] = d.layers.as_slice() else {
        panic!("two layers, not {}", d.layers.len())
    };
    assert_eq!(tiles.effects[0].kind, "motion_tile");
    assert_eq!(tiles.matte.map(|m| m.layer), Some(figure.id));
}

#[test]
fn a_file_cannot_ask_for_endless_layers() {
    // Each mask is in the next one, and each blurred group too.
    let masks: String = (1..60)
        .map(|i| {
            format!(
                r##"<mask id="m{i}"><g mask="url(#m{})"><rect width="50" height="50" fill="#fff"/><circle r="9" fill="#888"/></g></mask>"##,
                i - 1
            )
        })
        .collect();
    let d = put(&format!(
        r##"<mask id="m0"><circle r="40" fill="#fff"/></mask>{masks}<rect id="r" width="40" height="40" mask="url(#m59)"/>"##
    ));
    assert!(!d.left_out.is_empty());
    let soft = r#"<g filter="url(#f)"><rect width="9" height="9"/>"#.repeat(60);
    let d = put(&format!(
        r#"<filter id="f"><feOffset dx="1"/><feMerge><feMergeNode/><feMergeNode in="SourceGraphic"/></feMerge></filter>{soft}{}"#,
        "</g>".repeat(60)
    ));
    let all: usize = d.layers.len() + d.sheets.iter().map(|s| s.layers.len()).sum::<usize>();
    assert!(
        all <= 2 * MAX_LAYERS && d.sheets.len() <= MAX_SHEETS,
        "{all}"
    );
}
