// SPDX-License-Identifier: GPL-3.0-only
//! A net over a part of the picture. Its knots are pulled, and it holds together.

type Place = [f64; 2];

/// Square cells, with a knot at every corner, and how far each knot has gone.
#[derive(Clone, Debug)]
pub(crate) struct Net {
    corner: Place,
    cell: f64,
    wide: usize,
    high: usize,
    gone: Vec<Place>,
    /// What pulls each knot, as the sums of squares: to itself and the eight around it. The
    /// parts of a pull are xx, xy and yy.
    m: Vec<[[f64; 3]; 9]>,
    v: Vec<Place>,
}

impl Net {
    /// Over what lies between two corners, with so many cells along the longer side.
    pub fn new(a: Place, b: Place, cells: f64) -> Net {
        let long = (b[0] - a[0]).max(b[1] - a[1]).max(1.0);
        let cell = long / cells;
        // One more around it.
        let count = |i: usize| ((b[i] - a[i]) / cell).ceil().max(1.0) as usize + 3;
        let (wide, high) = (count(0), count(1));
        Net {
            corner: a.map(|v| v - cell),
            cell,
            wide,
            high,
            gone: vec![[0.0; 2]; wide * high],
            m: Vec::new(),
            v: Vec::new(),
        }
    }

    /// The same with other cells.
    pub fn finer(&self, a: Place, b: Place, cells: f64) -> Net {
        let mut new = Net::new(a, b, cells);
        for i in 0..new.gone.len() {
            let at = [
                new.corner[0] + (i % new.wide) as f64 * new.cell,
                new.corner[1] + (i / new.wide) as f64 * new.cell,
            ];
            let to = self.moved(at);
            new.gone[i] = [to[0] - at[0], to[1] - at[1]];
        }
        new
    }

    /// The knots around a place, and how much of each is in it.
    fn knots(&self, p: Place) -> ([usize; 4], [f64; 4]) {
        let of = |i: usize, count: usize| {
            let x = ((p[i] - self.corner[i]) / self.cell).clamp(0.0, (count - 1) as f64);
            let from = (x as usize).min(count - 2);
            (from, x - from as f64)
        };
        let ((x, fx), (y, fy)) = (of(0, self.wide), of(1, self.high));
        let i = y * self.wide + x;
        let parts = [
            (1.0 - fx) * (1.0 - fy),
            fx * (1.0 - fy),
            (1.0 - fx) * fy,
            fx * fy,
        ];
        ([i, i + 1, i + self.wide, i + self.wide + 1], parts)
    }

    pub fn moved(&self, p: Place) -> Place {
        let (knots, parts) = self.knots(p);
        let mut to = p;
        for (i, w) in knots.iter().zip(parts) {
            to[0] += self.gone[*i][0] * w;
            to[1] += self.gone[*i][1] * w;
        }
        to
    }

    /// How much the net is stretched at a place, as a part of its size: nothing if all around goes
    /// the same way.
    pub fn stretched(&self, p: Place) -> f64 {
        let ([a, b, c, d], _) = self.knots(p);
        let by = |i: usize, j: usize| {
            let (a, b) = (self.gone[i], self.gone[j]);
            (a[0] - b[0]).hypot(a[1] - b[1])
        };
        (by(a, b) + by(c, d)).max(by(a, c) + by(b, d)) / (2.0 * self.cell)
    }

    /// Nothing pulls.
    pub fn begin(&mut self) {
        self.m.clear();
        self.m.resize(self.gone.len(), [[0.0; 3]; 9]);
        self.v.clear();
        self.v.resize(self.gone.len(), [0.0; 2]);
    }

    /// The place that was at `p` wants to go on by the step d for which `m d = v`.
    pub fn pull(&mut self, p: Place, m: [f64; 3], v: Place) {
        let (knots, parts) = self.knots(p);
        for (a, (i, wa)) in knots.iter().zip(parts).enumerate() {
            self.v[*i][0] += v[0] * wa;
            self.v[*i][1] += v[1] * wa;
            for (b, wb) in parts.iter().enumerate() {
                // From one corner of the cell to another.
                let side = |n: usize| (n % 2, n / 2);
                let ((ax, ay), (bx, by)) = (side(a), side(b));
                let to = (by + 1 - ay) * 3 + (bx + 1 - ax);
                for (sum, m) in self.m[*i][to].iter_mut().zip(m) {
                    *sum += m * wa * wb;
                }
            }
        }
    }

    /// Give way to what pulls, no knot by more than `most`; how far the farthest went.
    pub fn settle(&mut self, hold: f64, most: f64) -> f64 {
        let n = self.gone.len();
        let pulled = self.m.iter().filter(|m| m[4][0] + m[4][2] > 0.0).count();
        if pulled == 0 {
            return 0.0;
        }
        let all: f64 = self.m.iter().map(|m| m[4][0] + m[4][2]).sum();
        // As strong as what pulls a usual knot.
        let hold = hold * all / (2 * pulled) as f64 + 1e-9;
        let around = |i: usize| {
            let (x, y) = (i % self.wide, i / self.wide);
            [
                (x > 0).then(|| i - 1),
                (x + 1 < self.wide).then(|| i + 1),
                (y > 0).then(|| i - self.wide),
                (y + 1 < self.high).then(|| i + self.wide),
            ]
        };
        let times = |x: &[Place], out: &mut [Place]| {
            for i in 0..n {
                // A little against drifting off where nothing pulls at all.
                let mut sum = x[i].map(|v| v * hold * 0.002);
                for j in around(i).into_iter().flatten() {
                    sum[0] += hold * (x[i][0] - x[j][0]);
                    sum[1] += hold * (x[i][1] - x[j][1]);
                }
                for (to, m) in self.m[i].iter().enumerate() {
                    if *m != [0.0; 3] {
                        let j = i + to / 3 * self.wide + to % 3 - self.wide - 1;
                        sum[0] += m[0] * x[j][0] + m[1] * x[j][1];
                        sum[1] += m[1] * x[j][0] + m[2] * x[j][1];
                    }
                }
                out[i] = sum;
            }
        };
        let own: Vec<Place> = (0..n)
            .map(|i| {
                let held = hold * around(i).iter().flatten().count() as f64;
                [self.m[i][4][0] + held, self.m[i][4][2] + held]
            })
            .collect();
        // What the net holds against as it is now.
        let mut rest = self.v.clone();
        for (i, rest) in rest.iter_mut().enumerate() {
            for j in around(i).into_iter().flatten() {
                rest[0] -= hold * (self.gone[i][0] - self.gone[j][0]);
                rest[1] -= hold * (self.gone[i][1] - self.gone[j][1]);
            }
        }
        // Conjugate gradients.
        let dot = |a: &[Place], b: &[Place]| -> f64 {
            a.iter()
                .zip(b)
                .map(|(a, b)| a[0] * b[0] + a[1] * b[1])
                .sum()
        };
        let eased = |r: &[Place]| -> Vec<Place> {
            let both = r.iter().zip(&own);
            both.map(|(r, o)| [r[0] / o[0], r[1] / o[1]]).collect()
        };
        let mut x = vec![[0.0; 2]; n];
        let mut z = eased(&rest);
        let mut p = z.clone();
        let mut size = dot(&rest, &z);
        let enough = size * 1e-8;
        let mut turned = vec![[0.0; 2]; n];
        for _ in 0..200 {
            if size <= enough || size <= 0.0 {
                break;
            }
            times(&p, &mut turned);
            let part = size / dot(&p, &turned);
            if !part.is_finite() {
                break;
            }
            for i in 0..n {
                for c in 0..2 {
                    x[i][c] += part * p[i][c];
                    rest[i][c] -= part * turned[i][c];
                }
            }
            z = eased(&rest);
            let next = dot(&rest, &z);
            let on = next / size;
            size = next;
            for i in 0..n {
                p[i] = [z[i][0] + on * p[i][0], z[i][1] + on * p[i][1]];
            }
        }
        let mut farthest: f64 = 0.0;
        for (gone, d) in self.gone.iter_mut().zip(x) {
            let long = d[0].hypot(d[1]);
            if !long.is_finite() {
                continue;
            }
            let part = if long > most { most / long } else { 1.0 };
            gone[0] += d[0] * part;
            gone[1] += d[1] * part;
            farthest = farthest.max(long * part);
        }
        farthest
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_pulled_goes_there_and_takes_the_rest_along() {
        let mut net = Net::new([0.0; 2], [100.0, 60.0], 8.0);
        // Everything by the same way: the net does not hold against that.
        for _ in 0..20 {
            net.begin();
            for i in 0..200 {
                let p = [(i % 20) as f64 * 5.0, (i / 20) as f64 * 6.0];
                let to = net.moved(p);
                let left = [p[0] + 7.0 - to[0], p[1] - 3.0 - to[1]];
                net.pull(p, [1.0, 0.0, 1.0], left);
            }
            net.settle(0.3, 2.0);
        }
        for p in [[0.0, 0.0], [50.0, 30.0], [99.0, 59.0]] {
            let to = net.moved(p);
            assert!((to[0] - p[0] - 7.0).abs() < 0.05, "{to:?}");
            assert!((to[1] - p[1] + 3.0).abs() < 0.05, "{to:?}");
        }
        // Finer cells do not change where it is.
        let fine = net.finer([0.0; 2], [100.0, 60.0], 12.0);
        let (a, b) = (net.moved([33.0, 21.0]), fine.moved([33.0, 21.0]));
        assert!((a[0] - b[0]).hypot(a[1] - b[1]) < 0.05);
    }

    #[test]
    fn a_net_that_nothing_pulls_stays() {
        let mut net = Net::new([0.0; 2], [1.0, 1.0], 3.0);
        net.begin();
        assert_eq!(net.settle(0.3, 2.0), 0.0);
        assert_eq!(net.moved([0.5, 0.5]), [0.5, 0.5]);
    }
}
