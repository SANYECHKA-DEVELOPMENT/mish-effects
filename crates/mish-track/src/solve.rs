// SPDX-License-Identifier: GPL-3.0-only
//! Linear equations of a few unknowns.

/// The `x` of `m x = v`, for a symmetric matrix of which the lower half is given. `None` if it
/// has no single answer.
pub fn solve<const N: usize>(mut m: [[f64; N]; N], mut v: [f64; N]) -> Option<[f64; N]> {
    // Cholesky, in place.
    for i in 0..N {
        for j in 0..=i {
            let known: f64 = (0..j).map(|k| m[i][k] * m[j][k]).sum();
            let left = m[i][j] - known;
            if i == j {
                // What is left of a line that depends on the others is but rounding.
                if left.is_nan() || left <= m[i][i].abs() * 1e-12 {
                    return None;
                }
                m[i][i] = left.sqrt();
            } else {
                m[i][j] = left / m[j][j];
            }
        }
    }
    for i in 0..N {
        let known: f64 = (0..i).map(|k| m[i][k] * v[k]).sum();
        v[i] = (v[i] - known) / m[i][i];
    }
    for i in (0..N).rev() {
        let known: f64 = (i + 1..N).map(|k| m[k][i] * v[k]).sum();
        v[i] = (v[i] - known) / m[i][i];
    }
    v.iter().all(|x| x.is_finite()).then_some(v)
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn equations_are_solved_or_refused() {
        let x = solve([[4.0, 0.0], [2.0, 3.0]], [2.0, 5.0]).expect("an answer");
        assert!((x[0] + 0.5).abs() < 1e-12 && (x[1] - 2.0).abs() < 1e-12);
        assert_eq!(solve([[1.0, 0.0], [2.0, 4.0]], [1.0, 2.0]), None);
        assert_eq!(solve([[f64::NAN]], [1.0]), None);
        assert_eq!(solve([[0.0]], [0.0]), None);
    }
}
