//! A discrete classroom channel with and without enough cyclic prefix.
use std::{f64::consts::TAU, ops::{Add, Mul, Sub}};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct C(f64, f64);

impl Add for C {
    type Output = Self;
    fn add(self, b: Self) -> Self { Self(self.0 + b.0, self.1 + b.1) }
}
impl Sub for C {
    type Output = Self;
    fn sub(self, b: Self) -> Self { Self(self.0 - b.0, self.1 - b.1) }
}
impl Mul for C {
    type Output = Self;
    fn mul(self, b: Self) -> Self {
        Self(self.0 * b.0 - self.1 * b.1, self.0 * b.1 + self.1 * b.0)
    }
}
impl C {
    fn abs(self) -> f64 { self.0.hypot(self.1) }
}

fn receive(prev: &[C], block: &[C], taps: &[C], cp: usize) -> Result<Vec<C>, &'static str> {
    let n = block.len();
    if n == 0 || prev.len() != n || taps.is_empty() || taps.len() > n || cp > n {
        return Err("equal nonempty blocks, 1..N taps, and a prefix in 0..N required");
    }
    let stream = [prev, &block[n-cp..], block].concat();
    Ok((0..n).map(|i| taps.iter().enumerate()
        .fold(C::default(), |s, (j, h)| s + *h * stream[n + cp + i - j]))
        .collect())
}

fn dft(samples: &[C]) -> Vec<C> {
    let n = samples.len();
    (0..n).map(|k| samples.iter().enumerate().fold(C::default(), |s, (j, x)| {
        let (sin, cos) = (-TAU * k as f64 * j as f64 / n as f64).sin_cos();
        s + *x * C(cos, sin)
    })).collect()
}

fn max_tone_error(received: &[C], block: &[C], taps: &[C]) -> f64 {
    let mut h = taps.to_vec();
    h.resize(block.len(), C::default());
    dft(received).into_iter().zip(dft(&h)).zip(dft(block))
        .map(|((y,h),x)| (y - h*x).abs()).fold(0., f64::max)
}

fn main() {
    let prev = [C(0.,0.), C(0.,0.), C(0.,0.), C(4.,0.)];
    let block = [C(1.,0.), C(0.,0.), C(2.,0.), C(3.,0.)];
    let taps = [C(1.,0.), C(0.,0.), C(0.5,0.)];
    for cp in [1, 2] {
        let y = receive(&prev, &block, &taps, cp).unwrap();
        println!("prefix {cp}: first sample {:.1}; max tone mismatch {:.6}",
                 y[0].0, max_tone_error(&y, &block, &taps));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn circulant_columns_and_dft() {
        let mut checks = 0;
        for n in 2..=7 {
            for m in 1..=n {
                let taps: Vec<_> = (0..m).map(|i| C((-0.5f64).powi(i as i32),0.)).collect();
                let mut pulse = taps.clone();
                pulse.resize(n,C::default());
                for index in 0..n {
                    for phase in [C(1.,0.),C(-1.,0.),C(0.,1.),C(0.,-1.)] {
                        let mut x = vec![C::default();n];
                        x[index] = phase;
                        let mut expected = pulse.clone();
                        expected.rotate_right(index);
                        for v in &mut expected { *v = *v * phase; }
                        for cp in (m-1)..=n {
                            let y = receive(&vec![C(-2.,4.);n], &x, &taps, cp).unwrap();
                            assert_eq!(expected,y);
                            assert!(max_tone_error(&y,&x,&taps) < 1e-10);
                            checks += 1;
                        }
                    }
                }
            }
        }
        assert_eq!(checks,2400);
    }

    #[test]
    fn short_prefix_underlaps_previous_block() {
        let prev = [C(0.,0.), C(0.,0.), C(0.,0.), C(4.,0.)];
        let block = [C(1.,0.), C(0.,0.), C(2.,0.), C(3.,0.)];
        let taps = [C(1.,0.), C(0.,0.), C(0.5,0.)];
        let short = receive(&prev,&block,&taps,1).unwrap();
        assert_eq!(short, vec![C(3.,0.),C(1.5,0.),C(2.5,0.),C(3.,0.)]);
        assert!((max_tone_error(&short,&block,&taps) - 1.).abs() < 1e-12);
        assert!(receive(&prev,&block,&taps,8).is_err());
        assert!(receive(&prev[..1],&block,&taps,1).is_err());
        let y=dft(&[C(3.,0.),C(4.,0.),C(1.,0.),C(0.,0.)]);
        for (a,b) in y.into_iter().zip([C(8.,0.),C(2.,-4.),C(0.,0.),C(2.,4.)]) {
            assert!((a-b).abs()<1e-12);
        }
    }
}
