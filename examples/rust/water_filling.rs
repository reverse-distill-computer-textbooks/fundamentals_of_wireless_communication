//! Parallel Gaussian mode water filling (offline model).

fn allocate(floors: &[f64], budget: f64) -> Result<Vec<f64>, &'static str> {
    if floors.is_empty() || floors.iter().any(|b| !b.is_finite() || *b <= 0.0) {
        return Err("floors must be nonempty, positive, and finite");
    }
    if !budget.is_finite() || budget < 0.0 {
        return Err("budget must be finite and nonnegative");
    }
    let mut order: Vec<_> = (0..floors.len()).collect();
    order.sort_by(|&i, &j| floors[i].total_cmp(&floors[j]));
    let (mut remaining, mut active) = (budget, 1);
    for k in 1..order.len() {
        let gap = floors[order[k]] - floors[order[k - 1]];
        if gap >= remaining / k as f64 {
            break;
        }
        remaining -= k as f64 * gap;
        active += 1;
    }
    let highest = floors[order[active - 1]];
    let rise = remaining / active as f64;
    let mut powers = vec![0.0; floors.len()];
    for &i in &order[..active] {
        powers[i] = (highest - floors[i]) + rise;
    }
    Ok(powers)
}

fn rate(floors: &[f64], powers: &[f64]) -> Result<f64, &'static str> {
    if floors.is_empty() || floors.len() != powers.len() {
        return Err("floors and powers must have matching positive length");
    }
    let mut total = 0.0;
    for (&b, &p) in floors.iter().zip(powers) {
        if !b.is_finite() || b <= 0.0 || !p.is_finite() || p < 0.0 {
            return Err("invalid floor or power");
        }
        let snr = p / b;
        total += if snr.is_finite() {
            snr.ln_1p() / std::f64::consts::LN_2
        } else {
            p.log2() - b.log2()
        };
    }
    Ok(total)
}

fn main() {
    let floors = [1.0, 2.0, 8.0];
    for budget in [3.0, 13.0, 15.0] {
        let p = allocate(&floors, budget).unwrap();
        let output = p.iter().map(|v| format!("{v:.6}")).collect::<Vec<_>>().join(",");
        println!("P={budget:.0} allocation={output} rate={:.6} equal={:.6}",
                 rate(&floors, &p).unwrap(), rate(&floors, &[budget / 3.0; 3]).unwrap());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn independent_product_oracle() {
        let (mut fixtures, mut candidates) = (0, 0);
        for a in 1..=6 {
            for b in 1..=6 {
                for c in 1..=6 {
                    for budget in 0..=8 {
                        let q = 6 * budget;
                        let mut best = 0;
                        for i in 0..=q {
                            for j in 0..=q-i {
                                best = best.max((6*a+i)*(6*b+j)*(6*c+q-i-j));
                                candidates += 1;
                            }
                        }
                        let floors = [a as f64, b as f64, c as f64];
                        let p = allocate(&floors, budget as f64).unwrap();
                        assert!(p.iter().all(|&v| v >= 0.0));
                        assert!((p.iter().sum::<f64>() - budget as f64).abs() < 1e-12);
                        let oracle = (best as f64 / (216*a*b*c) as f64).log2();
                        assert!((rate(&floors, &p).unwrap() - oracle).abs() < 1e-12);
                        fixtures += 1;
                    }
                }
            }
        }
        assert_eq!((fixtures, candidates), (1944, 865080));
    }

    #[test]
    fn boundaries_and_validation() {
        assert_eq!(allocate(&[1., 2., 8.], 13.).unwrap(), [7., 6., 0.]);
        assert_eq!(allocate(&[1e100, 1e100], 1.).unwrap(), [0.5, 0.5]);
        assert_eq!(allocate(&[2., 1., 1.], 0.).unwrap(), [0., 0., 0.]);
        assert!(rate(&[1e-300], &[1e300]).unwrap() > 1000.);
        assert!(allocate(&[], 0.).is_err());
        assert!(allocate(&[1., 0.], 1.).is_err());
        assert!(allocate(&[f64::INFINITY], 1.).is_err());
        assert!(allocate(&[1.], -1.).is_err());
        assert!(allocate(&[1.], f64::NAN).is_err());
        assert!(rate(&[], &[]).is_err());
        assert!(rate(&[1., 2.], &[1.]).is_err());
        assert!(rate(&[0.], &[1.]).is_err());
        assert!(rate(&[1.], &[-1.]).is_err());
    }
}
