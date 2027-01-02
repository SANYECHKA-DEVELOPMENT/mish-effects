// SPDX-License-Identifier: GPL-3.0-only
//! The page as groups in groups.
//!
//! A PDF opens and closes clips, groups and named layers, and a layer may end inside a clip
//! that began within it. Here they always lie in each other. What changes nothing is not
//! written: a clip around all there is, or one that holds all that it clips.

use mish_vector::kurbo::{BezPath, PathEl, Point, Rect};
use std::fmt::Write;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Clip,
    Group,
    /// A named layer, or anything else the file marks.
    Mark,
}

#[derive(Debug)]
pub enum Node {
    Leaf(String),
    Group {
        /// The attributes of its `g`.
        tag: String,
        /// Whether the next one with the same attributes goes on with it.
        again: bool,
        bounds: Option<Rect>,
        nodes: Vec<Node>,
    },
}

/// Something that was opened and not closed yet.
#[derive(Debug)]
struct Open {
    kind: Kind,
    /// Without one, what it holds goes into what it is in.
    tag: Option<String>,
    /// What a clip leaves, if that is an upright rectangle.
    rect: Option<Rect>,
    /// What can be seen in it at most, as far as that is known.
    region: Rect,
    bounds: Option<Rect>,
    nodes: Vec<Node>,
}

#[derive(Debug)]
pub struct Tree {
    open: Vec<Open>,
}

fn join(a: Option<Rect>, b: Option<Rect>) -> Option<Rect> {
    match (a, b) {
        (Some(a), Some(b)) => Some(a.union(b)),
        (a, b) => a.or(b),
    }
}

/// Whether `a` holds all of `b`, but for what nobody sees.
fn holds(a: Rect, b: Rect) -> bool {
    let much = 1e-4 * b.width().abs().max(b.height().abs());
    a.x0 <= b.x0 + much && a.y0 <= b.y0 + much && a.x1 >= b.x1 - much && a.y1 >= b.y1 - much
}

impl Tree {
    /// `region` is all that can be seen of it.
    pub fn new(region: Rect) -> Tree {
        Tree {
            open: vec![Open {
                kind: Kind::Group,
                tag: Some(String::new()),
                rect: None,
                region,
                bounds: None,
                nodes: Vec::new(),
            }],
        }
    }

    pub fn depth(&self) -> usize {
        self.open.len()
    }

    /// What can be seen here at most.
    pub fn region(&self) -> Rect {
        self.open.last().map_or(Rect::ZERO, |o| o.region)
    }

    fn holder(&mut self) -> &mut Open {
        let at = self.open.iter().rposition(|o| o.tag.is_some());
        &mut self.open[at.unwrap_or(0)]
    }

    pub fn leaf(&mut self, text: String, bounds: Rect) {
        let holder = self.holder();
        holder.nodes.push(Node::Leaf(text));
        holder.bounds = join(holder.bounds, Some(bounds));
    }

    /// Open something. `rect` is what a clip leaves if that is an upright rectangle.
    pub fn push(&mut self, kind: Kind, tag: Option<String>, rect: Option<Rect>) {
        let around = self.region();
        let idle = kind == Kind::Clip && rect.is_some_and(|r| holds(r, around));
        let tag = tag.filter(|_| !idle);
        let region = rect.map_or(around, |r| r.intersect(around));
        let (mut nodes, mut bounds) = (Vec::new(), None);
        // The same clip again, or the same layer: one thing and not two.
        if kind != Kind::Group
            && let Some(own) = &tag
        {
            let holder = self.holder();
            let same =
                |n: &mut Node| matches!(n, Node::Group { tag, again: true, .. } if tag == own);
            if let Some(Node::Group {
                nodes: n,
                bounds: b,
                ..
            }) = holder.nodes.pop_if(same)
            {
                (nodes, bounds) = (n, b);
            }
        }
        self.open.push(Open {
            kind,
            tag,
            rect,
            region,
            bounds,
            nodes,
        });
    }

    /// Close the last one of a kind. What was opened in it and is still open goes on after it.
    pub fn pop(&mut self, kind: Kind) {
        // The first is the page itself.
        let Some(at) = self.open.iter().skip(1).rposition(|o| o.kind == kind) else {
            return;
        };
        let at = at + 1;
        let mut still = Vec::new();
        while self.open.len() > at + 1 {
            if let Some((kind, tag, rect)) = self.close() {
                still.push((kind, tag, rect));
            }
        }
        self.close();
        for (kind, tag, rect) in still.into_iter().rev() {
            self.push(kind, tag, rect);
        }
    }

    fn close(&mut self) -> Option<(Kind, Option<String>, Option<Rect>)> {
        let o = self.open.pop()?;
        let (tag, rect) = (o.tag.clone(), o.rect);
        if let Some(own) = o.tag
            && !o.nodes.is_empty()
        {
            let all = matches!((o.rect, o.bounds), (Some(r), Some(b)) if holds(r, b));
            let holder = self.holder();
            if all {
                holder.nodes.extend(o.nodes);
                holder.bounds = join(holder.bounds, o.bounds);
            } else {
                let seen = match (o.rect, o.bounds) {
                    (Some(r), Some(b)) => Some(r.intersect(b)),
                    (_, b) => b,
                };
                holder.nodes.push(Node::Group {
                    tag: own,
                    again: o.kind != Kind::Group,
                    bounds: o.bounds,
                    nodes: o.nodes,
                });
                holder.bounds = join(holder.bounds, seen);
            }
        }
        Some((o.kind, tag, rect))
    }

    /// All of it as SVG.
    pub fn text(mut self) -> String {
        while self.open.len() > 1 {
            self.close();
        }
        let mut out = String::new();
        for n in self.open.iter().flat_map(|o| &o.nodes) {
            write(&mut out, n);
        }
        out
    }
}

fn write(out: &mut String, n: &Node) {
    match n {
        Node::Leaf(text) => out.push_str(text),
        Node::Group { tag, nodes, .. } => {
            let _ = write!(out, "<g{tag}>");
            for n in nodes {
                write(out, n);
            }
            out.push_str("</g>\n");
        }
    }
}

/// A path as SVG writes it. None if a number in it is none.
pub fn data(path: &BezPath) -> Option<String> {
    let mut out = String::new();
    let mut fine = true;
    let mut put = |out: &mut String, letter: char, points: &[Point]| {
        out.push(letter);
        for p in points {
            let (x, y) = (p.x as f32, p.y as f32);
            fine &= x.is_finite() && y.is_finite();
            let _ = write!(out, "{x} {y} ");
        }
    };
    for e in path.elements() {
        match *e {
            PathEl::MoveTo(p) => put(&mut out, 'M', &[p]),
            PathEl::LineTo(p) => put(&mut out, 'L', &[p]),
            PathEl::QuadTo(a, p) => put(&mut out, 'Q', &[a, p]),
            PathEl::CurveTo(a, b, p) => put(&mut out, 'C', &[a, b, p]),
            PathEl::ClosePath => put(&mut out, 'Z', &[]),
        }
    }
    fine.then_some(out)
}

/// The rectangle a path is, if it is an upright one.
pub fn upright(path: &BezPath) -> Option<Rect> {
    let mut points = Vec::new();
    for (i, e) in path.elements().iter().enumerate() {
        match *e {
            PathEl::MoveTo(p) if i == 0 => points.push(p),
            PathEl::LineTo(p) if points.len() < 6 => points.push(p),
            PathEl::ClosePath => {}
            _ => return None,
        }
    }
    if points.len() == 5 && points[0] == points[4] {
        points.pop();
    }
    let [a, b, c, d] = points.try_into().ok()?;
    let near = |p: f64, q: f64| (p - q).abs() <= 1e-6 * (1.0 + p.abs());
    let across = near(a.y, b.y) && near(b.x, c.x) && near(c.y, d.y) && near(d.x, a.x);
    let down = near(a.x, b.x) && near(b.y, c.y) && near(c.x, d.x) && near(d.y, a.y);
    (across || down).then(|| Rect::from_points(a, c))
}
