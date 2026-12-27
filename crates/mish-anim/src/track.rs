// SPDX-License-Identifier: GPL-3.0-only
//! From a track to keyframes: a layer goes where the tracked points go.

use crate::eval::vec3_at;
use crate::time::{comp_time, layer_time};
use crate::transform::{Mat4, apply, transform_at, world_matrix};
use mish_core::layer::props;
use mish_core::property::{Keyframe, PropNode, path};
use mish_core::track::Tracker;
use mish_core::{Comp, Id, Layer, Property, Time, Value};

/// What follows the points. Direction and size need two of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Follow {
    pub position: bool,
    pub rotation: bool,
    pub scale: bool,
}

/// Why a layer cannot follow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The points are not known at one common time.
    Nothing,
    /// Where this layer is depends on an expression, which is not worked out here.
    Expression(Id),
    /// An expression moves the layer that is to follow.
    Own,
    /// The parent of the layer that is to follow is flattened to a line.
    Flat,
}

/// An expression says where the layer or one of its parents is.
fn by_expression(comp: &Comp, from: Option<Id>) -> Option<Id> {
    let mut cur = from;
    for _ in 0..=comp.layers.len() {
        let id = cur?;
        let l = comp.layers.get(&id)?;
        if moved_by_expression(l) {
            return Some(id);
        }
        cur = l.parent;
    }
    None
}

fn moved_by_expression(l: &Layer) -> bool {
    let Some(PropNode::Group(g)) = l.props.0.get(props::TRANSFORM) else {
        return false;
    };
    let mut own = g.0.iter().filter(|(name, _)| *name != props::OPACITY);
    own.any(|(_, n)| matches!(n, PropNode::Prop(p) if p.live_expression().is_some()))
}

/// The points in the composition at one time.
struct Place {
    t: Time,
    at: [f64; 2],
    /// Radians, going on past a whole turn, and pixels, from the first point to the second.
    angle: f64,
    long: f64,
}

fn places(comp: &Comp, source: Id, tracker: &Tracker) -> Vec<Place> {
    let Some(l) = comp.layers.get(&source) else {
        return Vec::new();
    };
    let Some(first) = tracker.points.front() else {
        return Vec::new();
    };
    let second = tracker.points.get(1);
    let mut out: Vec<Place> = Vec::with_capacity(first.samples.len());
    for s in &first.samples {
        let inside = |[a, b]: [Time; 2]| a <= s.time && s.time <= b;
        if second.is_some_and(|p| !p.range().is_some_and(inside)) {
            continue;
        }
        let t = comp_time(l, s.time);
        let world = world_matrix(comp, source, t);
        let to = |p: [f64; 2]| {
            let q = apply(&world, [p[0], p[1], 0.0]);
            [q[0], q[1]]
        };
        let at = to(s.at);
        let far = second
            .and_then(|p| p.at(s.time))
            .map_or([1.0, 0.0], |p| [0, 1].map(|i| to(p)[i] - at[i]));
        let mut angle = far[1].atan2(far[0]);
        if let Some(before) = out.last() {
            let turn = std::f64::consts::TAU;
            angle += ((before.angle - angle) / turn).round() * turn;
        }
        out.push(Place {
            t,
            at,
            angle,
            long: far[0].hypot(far[1]),
        });
    }
    out
}

/// The x and y part of a matrix: the directions of its two axes, and where it puts the corner.
type Flat = [[f64; 2]; 3];

fn flat(m: &Mat4) -> Flat {
    [0, 1, 3].map(|c| [m[0][c], m[1][c]])
}

fn back(m: &Flat, p: [f64; 2]) -> Option<[f64; 2]> {
    let det = m[0][0] * m[1][1] - m[1][0] * m[0][1];
    if !det.is_finite() || det.abs() < 1e-12 {
        return None;
    }
    let d = [p[0] - m[2][0], p[1] - m[2][1]];
    Some([
        (d[0] * m[1][1] - d[1] * m[1][0]) / det,
        (d[1] * m[0][0] - d[0] * m[0][1]) / det,
    ])
}

/// Where the first point is in the composition at the time nearest to `now`.
pub fn first_place(comp: &Comp, source: Id, tracker: &Tracker, now: Time) -> Option<[f64; 2]> {
    let all = places(comp, source, tracker);
    let near = all.iter().min_by_key(|p| (p.t.0 - now.0).abs())?;
    Some(near.at)
}

/// The properties of `layer` with which it follows a tracker of the layer `source`, by their
/// paths. What it follows with is as it is at `now`: from there it goes with the points, turns
/// with them and grows with them. Its keyframes before and after the track stay.
///
/// `layer` does not have to be in the composition yet, but its parent has.
pub fn follow(
    comp: &Comp,
    source: Id,
    tracker: &Tracker,
    layer: &Layer,
    what: Follow,
    now: Time,
) -> Result<Vec<(Vec<String>, Property)>, Refused> {
    if moved_by_expression(layer) {
        return Err(Refused::Own);
    }
    if let Some(id) = by_expression(comp, Some(source)).or(by_expression(comp, layer.parent)) {
        return Err(Refused::Expression(id));
    }
    let two = tracker.points.len() > 1;
    let what = Follow {
        rotation: what.rotation && two,
        scale: what.scale && two,
        ..what
    };
    let all = places(comp, source, tracker);
    let near = all.iter().min_by_key(|p| (p.t.0 - now.0).abs());
    let start = near.filter(|p| p.long > 1e-6).ok_or(Refused::Nothing)?;
    let parent = |t| layer.parent.map(|p| flat(&world_matrix(comp, p, t)));
    let to_comp = |m: &Option<Flat>, p: [f64; 2]| match m {
        Some(m) => [0, 1].map(|i| m[0][i] * p[0] + m[1][i] * p[1] + m[2][i]),
        None => p,
    };
    // How a parent turns and sizes, by its first axis; and whether it mirrors.
    let of_parent = |m: &Option<Flat>| match m {
        Some(m) => {
            let det = m[0][0] * m[1][1] - m[1][0] * m[0][1];
            let long = m[0][0].hypot(m[0][1]);
            (m[0][1].atan2(m[0][0]), long, det.signum())
        }
        None => (0.0, 1.0, 1.0),
    };
    let tr = |n: &str| path(&[props::TRANSFORM, n]);
    let had = transform_at(layer, layer_time(layer, start.t));
    let space = parent(start.t);
    let from = to_comp(&space, [had.position[0], had.position[1]]);
    let (parent_angle, parent_long, _) = of_parent(&space);

    // The new values at each time, by property.
    let mut out: Vec<(Vec<String>, Property)> = Vec::new();
    let names: &[(&str, bool)] = &[
        (props::POSITION, what.position && !layer.position_separated),
        (props::POSITION_X, what.position && layer.position_separated),
        (props::POSITION_Y, what.position && layer.position_separated),
        (props::ROTATION_Z, what.rotation),
        (props::SCALE, what.scale),
    ];
    for (name, _) in names.iter().filter(|(_, on)| *on) {
        if let Some(p) = layer.props.get(&tr(name)) {
            out.push((tr(name), p.clone()));
        }
    }
    let times = all.iter().map(|p| layer_time(layer, p.t));
    let (Some(a), Some(b)) = (times.clone().min(), times.max()) else {
        return Err(Refused::Nothing);
    };
    for (_, p) in &mut out {
        p.keys = p
            .keys
            .iter()
            .filter(|k| k.time < a || k.time > b)
            .cloned()
            .collect();
    }
    let mut last = parent_angle;
    let mut turns = Vec::with_capacity(all.len());
    for p in &all {
        // The parent goes on turning past half a turn too.
        let (angle, ..) = of_parent(&parent(p.t));
        let turn = std::f64::consts::TAU;
        last = angle + ((last - angle) / turn).round() * turn;
        turns.push(last);
    }
    let own = all.iter().position(|p| p.t == start.t).unwrap_or(0);
    let shift = turns[own] - parent_angle;
    for (p, parent_now) in all.iter().zip(turns) {
        let space = parent(p.t);
        let angle = if what.rotation {
            p.angle - start.angle
        } else {
            0.0
        };
        let size = if what.scale { p.long / start.long } else { 1.0 };
        let (sin, cos) = angle.sin_cos();
        let d = [from[0] - start.at[0], from[1] - start.at[1]];
        let to = [
            p.at[0] + size * (cos * d[0] - sin * d[1]),
            p.at[1] + size * (sin * d[0] + cos * d[1]),
        ];
        let position = match &space {
            Some(m) => back(m, to).ok_or(Refused::Flat)?,
            None => to,
        };
        let (_, long, side) = of_parent(&space);
        let turned = angle - (parent_now - shift - parent_angle);
        let sized = size * parent_long / long;
        let time = layer_time(layer, p.t);
        for (path, prop) in &mut out {
            let value = match path[1].as_str() {
                props::POSITION => with_xy(&prop.value, vec3_at(prop, time), position),
                props::POSITION_X => Value::Scalar(position[0]),
                props::POSITION_Y => Value::Scalar(position[1]),
                props::ROTATION_Z => Value::Scalar(had.rotation[2] + turned.to_degrees() * side),
                _ => {
                    let s = [0, 1].map(|i| had.scale[i] * sized);
                    with_xy(&prop.value, had.scale, s)
                }
            };
            let dims = prop.temporal_dims();
            prop.set_key(Keyframe::linear(time, value, dims));
        }
    }
    Ok(out)
}

/// With new x and y; the third number stays as it was.
fn with_xy(like: &Value, now: [f64; 3], p: [f64; 2]) -> Value {
    match like {
        Value::Vec2(_) => Value::Vec2(p),
        _ => Value::Vec3([p[0], p[1], now[2]]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mish_core::layer::LayerKind;
    use mish_core::project::{CompSettings, MotionBlur};
    use mish_core::time::{FLICKS_PER_SECOND, FrameRate};
    use mish_core::track::{TrackPoint, TrackSample};

    const FILM: Id = Id(2);
    const TITLE: Id = Id(3);
    const HANDLE: Id = Id(4);

    fn at(frame: i64) -> Time {
        FrameRate::FPS_25.frame_to_time(frame)
    }

    fn tr(n: &str) -> Vec<String> {
        path(&[props::TRANSFORM, n])
    }

    fn set(l: &mut Layer, name: &str, v: Value) {
        l.props.get_mut(&tr(name)).expect("there").value = v;
    }

    fn comp() -> Comp {
        let mut c = Comp::new(CompSettings {
            width: 640,
            height: 360,
            pixel_aspect: [1, 1],
            frame_rate: FrameRate::FPS_25,
            duration: Time(4 * FLICKS_PER_SECOND),
            start_time: Time::ZERO,
            background: [0.0; 3],
            motion_blur: MotionBlur::default(),
        });
        let end = c.settings.duration;
        for id in [FILM, TITLE, HANDLE] {
            c.layers
                .insert(id, Layer::new("", LayerKind::Null, Time::ZERO, end));
            c.order.push_back(id);
        }
        // The film is smaller, turned and somewhere else, and starts later.
        let film = c.layers.get_mut(&FILM).expect("film");
        set(film, props::POSITION, Value::Vec3([40.0, 30.0, 0.0]));
        set(film, props::SCALE, Value::Vec3([50.0, 50.0, 100.0]));
        set(film, props::ROTATION_Z, Value::Scalar(20.0));
        film.start_time = at(3);
        c
    }

    /// The film's pixels at a frame of the composition: two points that move, turn by 9 degrees
    /// a frame, which is more than a whole turn in all, and grow.
    fn spot(frame: i64) -> [[f64; 2]; 2] {
        let k = frame as f64;
        let (s, c) = (k * 9f64.to_radians()).sin_cos();
        let long = 80.0 * (1.0 + 0.01 * k);
        let a = [200.0 + 3.0 * k, 150.0 - k];
        [a, [a[0] + long * c, a[1] + long * s]]
    }

    fn tracker(points: usize) -> Tracker {
        let of = |n: usize| {
            let mut p = TrackPoint::new(at(7), spot(10)[n]);
            for f in 10..=60 {
                let sample = TrackSample {
                    time: at(f - 3),
                    at: spot(f)[n],
                    confidence: 1.0,
                };
                p.put(sample, Time(1));
            }
            p
        };
        Tracker {
            name: "Track".into(),
            points: (0..points).map(of).collect(),
        }
    }

    const ALL: Follow = Follow {
        position: true,
        rotation: true,
        scale: true,
    };

    /// The composition with the title following.
    fn followed(mut c: Comp, points: usize, what: Follow, now: i64) -> Comp {
        let made = follow(&c, FILM, &tracker(points), &c.layers[&TITLE], what, at(now));
        for (path, p) in made.expect("it follows") {
            *c.layers[&TITLE].props.get_mut(&path).expect("there") = p;
        }
        c
    }

    fn put(c: &Comp, id: Id, p: [f64; 2], frame: i64) -> [f64; 2] {
        let q = apply(&world_matrix(c, id, at(frame)), [p[0], p[1], 0.0]);
        [q[0], q[1]]
    }

    fn assert_near(a: [f64; 2], b: [f64; 2], what: &str) {
        let far = (a[0] - b[0]).hypot(a[1] - b[1]);
        assert!(far < 1e-6, "{what}: {a:?} is not {b:?}");
    }

    /// Something of the title that is over something of the film stays over it.
    fn stays(c: &Comp, now: i64) {
        // Of the film, by its two points; of the title, where that is at `now`.
        let of_film = |f: i64, u: f64, v: f64| {
            let [a, b] = spot(f);
            let d = [b[0] - a[0], b[1] - a[1]];
            let p = [a[0] + u * d[0] - v * d[1], a[1] + u * d[1] + v * d[0]];
            put(c, FILM, p, f)
        };
        let title = flat(&world_matrix(c, TITLE, at(now)));
        for (u, v) in [(0.0, 0.0), (1.0, 0.0), (0.4, 0.7)] {
            let own = back(&title, of_film(now, u, v)).expect("not flat");
            for f in 10..=60 {
                assert_near(
                    put(c, TITLE, own, f),
                    of_film(f, u, v),
                    &format!("frame {f}"),
                );
            }
        }
    }

    #[test]
    fn a_layer_goes_turns_and_grows_with_two_points() {
        let mut c = comp();
        let l = c.layers.get_mut(&TITLE).expect("title");
        set(l, props::POSITION, Value::Vec3([300.0, 100.0, 7.0]));
        set(l, props::ROTATION_Z, Value::Scalar(-15.0));
        let now = followed(c, 2, ALL, 25);
        let had = transform_at(&now.layers[&TITLE], at(25));
        assert_near([had.position[0], had.position[1]], [300.0, 100.0], "at now");
        assert!((had.rotation[2] + 15.0).abs() < 1e-9 && had.position[2] == 7.0);
        stays(&now, 25);
    }

    #[test]
    fn under_a_moving_parent_too() {
        for mirrored in [100.0, -100.0] {
            let mut c = comp();
            let h = c.layers.get_mut(&HANDLE).expect("handle");
            set(h, props::SCALE, Value::Vec3([200.0, 2.0 * mirrored, 100.0]));
            let turn = h.props.get_mut(&tr(props::ROTATION_Z)).expect("turn");
            for (f, v) in [(0, 0.0), (90, 700.0)] {
                turn.set_key(Keyframe::linear(at(f), Value::Scalar(v), 1));
            }
            c.layers.get_mut(&TITLE).expect("title").parent = Some(HANDLE);
            stays(&followed(c, 2, ALL, 40), 40);
        }
    }

    #[test]
    fn one_point_gives_the_place_only_and_other_keys_stay() {
        let mut c = comp();
        let l = c.layers.get_mut(&TITLE).expect("title");
        let p = l.props.get_mut(&tr(props::POSITION)).expect("position");
        for (f, x) in [(2, 1.0), (30, 2.0), (80, 3.0)] {
            p.set_key(Keyframe::linear(at(f), Value::Vec3([x, 0.0, 0.0]), 1));
        }
        let now = followed(c, 1, ALL, 10);
        let l = &now.layers[&TITLE];
        let p = l.props.get(&tr(props::POSITION)).expect("position");
        assert_eq!(p.keys.len(), 51 + 2);
        assert_eq!((p.keys[0].time, p.keys[52].time), (at(2), at(80)));
        assert!(
            !l.props
                .get(&tr(props::ROTATION_Z))
                .expect("turn")
                .is_animated()
        );
        let gap = |f: i64| {
            let (a, b) = (
                put(&now, TITLE, [0.0; 2], f),
                put(&now, FILM, spot(f)[0], f),
            );
            [a[0] - b[0], a[1] - b[1]]
        };
        for f in 10..=60 {
            assert_near(gap(f), gap(10), "the distance");
        }
    }

    #[test]
    fn separate_dimensions_follow_too() {
        let mut c = comp();
        let l = c.layers.get_mut(&TITLE).expect("title");
        l.position_separated = true;
        l.props.remove(&tr(props::POSITION));
        for n in [props::POSITION_X, props::POSITION_Y, props::POSITION_Z] {
            l.props.insert(&tr(n), Property::new(Value::Scalar(5.0)));
        }
        stays(&followed(c, 2, ALL, 60), 60);
    }

    #[test]
    fn what_cannot_be_followed_is_refused() {
        let c = comp();
        let title = &c.layers[&TITLE];
        let mut empty = tracker(1);
        empty.points[0].samples.clear();
        assert_eq!(
            follow(&c, FILM, &empty, title, ALL, at(0)),
            Err(Refused::Nothing)
        );
        // Two points that are never known together.
        let mut apart = tracker(2);
        apart.points[1] = TrackPoint::new(at(90), [0.0; 2]);
        assert_eq!(
            follow(&c, FILM, &apart, title, ALL, at(0)),
            Err(Refused::Nothing)
        );
        let mut c = comp();
        let film = c.layers.get_mut(&FILM).expect("film");
        let turn = film.props.get_mut(&tr(props::ROTATION_Z)).expect("turn");
        turn.expression = Some(Box::new(mish_core::Expression {
            text: "time * 9".into(),
            enabled: true,
        }));
        let itself = follow(&c, FILM, &tracker(1), &c.layers[&FILM], ALL, at(0));
        let title = &c.layers[&TITLE];
        let wrong = follow(&c, FILM, &tracker(1), title, ALL, at(0));
        assert_eq!(wrong, Err(Refused::Expression(FILM)));
        assert_eq!(itself, Err(Refused::Own));
        let mut c = comp();
        let h = c.layers.get_mut(&HANDLE).expect("handle");
        set(h, props::SCALE, Value::Vec3([0.0, 100.0, 100.0]));
        c.layers.get_mut(&TITLE).expect("title").parent = Some(HANDLE);
        let title = &c.layers[&TITLE];
        let wrong = follow(&c, FILM, &tracker(1), title, ALL, at(0));
        assert_eq!(wrong, Err(Refused::Flat));
    }
}
