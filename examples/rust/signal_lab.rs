//! Dependency-free direct DFT lab for small integer examples.
use std::f64::consts::TAU;

type Complex = (f64, f64);

fn mul((a, b): Complex, (c, d): Complex) -> Complex {
    (a * c - b * d, a * d + b * c)
}

fn linear(x: &[i64], h: &[i64]) -> Vec<i128> {
    assert!(!x.is_empty() && !h.is_empty(), "nonempty inputs required");
    let mut out = vec![0_i128; x.len() + h.len() - 1];
    for (i, &a) in x.iter().enumerate() {
        for (j, &b) in h.iter().enumerate() {
            let product = i128::from(a) * i128::from(b);
            out[i + j] = out[i + j].checked_add(product).expect("integer overflow");
        }
    }
    out
}

fn dft(x: &[Complex], inverse: bool) -> Vec<Complex> {
    let n = x.len();
    let sign = if inverse { 1.0 } else { -1.0 };
    let scale = if inverse { n as f64 } else { 1.0 };
    (0..n).map(|k| {
        let (r, t) = x.iter().enumerate().fold((0.0, 0.0), |(sr, st), (j, &v)| {
            let angle = sign * TAU * k as f64 * j as f64 / n as f64;
            let (s, c) = angle.sin_cos();
            let (vr, vt) = mul(v, (c, s));
            (sr + vr, st + vt)
        });
        (r / scale, t / scale)
    }).collect()
}

fn spectral(x: &[i64], h: &[i64], n: usize) -> Vec<Complex> {
    assert!(!x.is_empty() && !h.is_empty() && n >= x.len().max(h.len()),
            "n must fit two nonempty input sequences");
    let transform = |values: &[i64]| {
        let mut padded: Vec<Complex> = values.iter().map(|&v| (v as f64, 0.0)).collect();
        padded.resize(n, (0.0, 0.0));
        dft(&padded, false)
    };
    let product: Vec<_> = transform(x).into_iter().zip(transform(h))
        .map(|(u, v)| mul(u, v)).collect();
    dft(&product, true)
}

fn fold(x: &[i128], n: usize) -> Vec<i128> {
    assert!(n > 0, "n must be positive");
    let mut out = vec![0_i128; n];
    for (j, &v) in x.iter().enumerate() {
        out[j % n] = out[j % n].checked_add(v).expect("integer overflow");
    }
    out
}

fn sample_cosine(frequency: f64, sample_rate: f64, count: usize) -> Vec<f64> {
    (0..count).map(|i| (TAU * frequency * i as f64 / sample_rate).cos()).collect()
}

fn render<T: ToString>(x: impl IntoIterator<Item = T>) -> String {
    x.into_iter().map(|v| v.to_string()).collect::<Vec<_>>().join(", ")
}

fn main() {
    let (x, h) = ([1, 2, -1], [1, 3]);
    let y = linear(&x, &h);
    println!("Linear: {}", render(y.iter()));
    for n in [3, 4] {
        let approx: Vec<i128> = spectral(&x, &h, n).into_iter()
            .map(|(r, _)| r.round() as i128).collect();
        assert_eq!(approx, fold(&y, n));
        println!("DFT N={n}: {}", render(approx));
    }
    let aliases = sample_cosine(1.0, 8.0, 12).into_iter()
        .zip(sample_cosine(9.0, 8.0, 12)).all(|(u, v)| (u - v).abs() < 1e-12);
    println!("At fs=8 Hz, tones 1 Hz and 9 Hz alias: {aliases}");
}

#[cfg(test)]
mod tests {
    use super::*;

    // Output-index oracle: sample the time-reversed, shifted kernel directly
    // on an n-point torus, independently of folding or a transform.
    fn torus(x: &[i64], h: &[i64], n: usize) -> Vec<i128> {
        (0..n).map(|k| (0..n).map(|j| {
            i128::from(*x.get(j).unwrap_or(&0)) *
            i128::from(*h.get((n + k - j) % n).unwrap_or(&0))
        }).sum()).collect()
    }

    fn small_inputs() -> Vec<Vec<i64>> {
        let mut out = Vec::new();
        for len in 1..=3 {
            for mut digits in 0..3_i64.pow(len) {
                out.push((0..len).map(|_| {
                    let value = digits % 3 - 1;
                    digits /= 3;
                    value
                }).collect());
            }
        }
        out
    }

    #[test]
    fn exhaustive_torus_and_padding() {
        let inputs = small_inputs();
        let mut fixtures = 0;
        for x in &inputs {
            for h in &inputs {
                let y = linear(x, h);
                let size = x.len() + h.len() - 1;
                assert_eq!(y, torus(x, h, size));
                for n in x.len().max(h.len())..=size + 1 {
                    let target = torus(x, h, n);
                    assert_eq!(fold(&y, n), target);
                    for ((real, imag), v) in spectral(x, h, n).into_iter().zip(target) {
                        assert!((real - v as f64).abs() < 1e-10 && imag.abs() < 1e-10);
                    }
                    fixtures += 1;
                }
            }
        }
        assert_eq!(fixtures, 5067);
    }

    #[test]
    fn aliasing() {
        let a = sample_cosine(1.0, 8.0, 12);
        let b = sample_cosine(9.0, 8.0, 12);
        let c = sample_cosine(2.0, 8.0, 12);
        assert!(a.iter().zip(b).all(|(u, v)| (u - v).abs() < 1e-12));
        assert!(a.iter().zip(c).any(|(u, v)| (u - v).abs() > 0.5));
    }
}
