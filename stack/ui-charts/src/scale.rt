//! The scale of an axis: round numbers around the data. Steps are 1, 2 or 5
//! times a power of ten, about five of them. A logarithmic scale marks powers
//! of ten.

/// How many steps a scale aims for.
const STEPS: f64 = 5.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Scale {
    inner: Inner,
}

#[derive(Clone, Debug, PartialEq)]
enum Inner {
    Linear {
        /// A step is `times` times ten to the power `power`.
        times: f64,
        power: i32,
        /// The ends, counted in steps from zero.
        first: f64,
        last: f64,
    },
    Log {
        low: f64,
        high: f64,
        ticks: Vec<f64>,
    },
}

impl Scale {
    /// A scale that holds all of `numbers`, and zero too if `with_zero`. No
    /// number at all gives 0 to 1, and one number gives it some room.
    ///
    /// Callers passing values directly should keep magnitudes within `1e300`
    /// (as `Chart` does): if `high - low` overflows `f64`, the scale falls
    /// back to `-1.0..=1.0`, so [`Scale::share`] for those endpoints is
    /// infinite.
    pub fn of(numbers: impl Iterator<Item = f64>, with_zero: bool) -> Scale {
        let zero = with_zero.then_some(0.0);
        let ends = numbers.filter(|n| n.is_finite()).chain(zero).fold(None, |ends: Option<(f64, f64)>, number| {
            Some(ends.map_or((number, number), |(low, high)| (low.min(number), high.max(number))))
        });
        let (mut low, mut high) = ends.unwrap_or((0.0, 1.0));
        // Numbers that are all but the same would need steps finer than an
        // f64 can tell apart.
        let largest = low.abs().max(high.abs());
        let tiny = largest < 1e-290;
        let span = high - low;
        if !span.is_finite() {
            low = -1.0;
            high = 1.0;
        } else if tiny || span <= largest * 1e-9 {
            let room = if tiny { 1.0 } else { largest / 10.0 };
            if !with_zero || low < 0.0 {
                low -= room;
            }
            if !with_zero || low >= 0.0 {
                high += room;
            }
        }
        let rough = ((high - low) / STEPS).max(1e-300);
        let power = rough.log10().floor();
        let size = rough / 10f64.powf(power);
        let times = [1.0, 2.0, 5.0].into_iter().find(|times| *times >= size).unwrap_or(10.0);
        let mut scale = Scale { inner: Inner::Linear { times, power: power as i32, first: 0.0, last: 0.0 } };
        let step = scale.at(1.0);
        if let Inner::Linear { first, last, .. } = &mut scale.inner {
            *first = (low / step).floor();
            *last = (high / step).ceil();
        }
        scale
    }

    /// A logarithmic scale that holds all of `numbers`. Marks land at powers
    /// of ten, and between them when the range is small. Zero and negative
    /// numbers give a clear error.
    pub fn log(numbers: impl Iterator<Item = f64>) -> Result<Scale, String> {
        let known: Vec<f64> = numbers.filter(|n| n.is_finite()).collect();
        if known.is_empty() {
            return Ok(Scale::log_from(1.0, 10.0));
        }
        if let Some(bad) = known.iter().copied().find(|n| *n <= 0.0) {
            return Err(format!("logarithmic scale needs positive numbers, got {bad}"));
        }
        let low = known.iter().copied().fold(f64::INFINITY, f64::min);
        let high = known.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let (low, high) = if (low - high).abs() <= f64::EPSILON * high.abs().max(1.0) {
            // One number: give it room on a log scale.
            let half = 10f64.powf(0.5);
            (low / half, high * half)
        } else {
            (low, high)
        };
        Ok(Scale::log_from(low, high))
    }

    fn log_from(low: f64, high: f64) -> Scale {
        let low_p = low.log10().floor() as i32;
        let high_p = high.log10().ceil() as i32;
        let decades = (high_p - low_p).max(1);
        let mut all = Vec::new();
        if decades <= 2 {
            // Small range: mark 1,2,3,4,5,6,7,8,9 within each decade.
            for p in low_p..=high_p {
                let base = 10f64.powi(p);
                for m in 1..=9 {
                    all.push(m as f64 * base);
                }
            }
            let top = 10f64.powi(high_p + 1);
            if all.last().copied() != Some(top) {
                all.push(top);
            }
        } else {
            for p in low_p..=high_p {
                all.push(10f64.powi(p));
            }
        }
        // Round outwards so the data is always inside the scale.
        let first = all.iter().rposition(|v| *v <= low * 1.000_000_001).unwrap_or(0);
        let last = all.iter().position(|v| *v >= high / 1.000_000_001).unwrap_or(all.len() - 1);
        let (first, last) = if first <= last { (first, last) } else { (0, all.len() - 1) };
        let ticks = all[first..=last].to_vec();
        let low = *ticks.first().unwrap();
        let high = *ticks.last().unwrap();
        Scale { inner: Inner::Log { low, high, ticks } }
    }

    /// The number `steps` steps from zero. Below 1 it divides by a whole
    /// power of ten, which is exact, so that 3 steps of 0.1 are 0.3.
    fn at(&self, steps: f64) -> f64 {
        match &self.inner {
            Inner::Linear { times, power, .. } => {
                let ten = 10f64.powi(power.abs());
                if *power < 0 { steps * times / ten } else { steps * times * ten }
            }
            Inner::Log { low, .. } => {
                // Not used for log ticks, but keep a sane value.
                low * 10f64.powf(steps)
            }
        }
    }

    /// The numbers to write along the axis, from the lowest.
    pub fn ticks(&self) -> Vec<f64> {
        match &self.inner {
            Inner::Linear { first, last, .. } => {
                let count = (last - first) as u32;
                (0..=count).map(|step| self.at(first + f64::from(step))).collect()
            }
            Inner::Log { ticks, .. } => ticks.clone(),
        }
    }

    /// Where `number` lies between the ends: 0 at the lowest, 1 at the
    /// highest.
    pub fn share(&self, number: f64) -> f64 {
        match &self.inner {
            Inner::Linear { first, last, .. } => {
                (number / self.at(1.0) - first) / (last - first)
            }
            Inner::Log { low, high, .. } => {
                let (low, high, number) = (low.log10(), high.log10(), number.log10());
                if (high - low).abs() <= f64::EPSILON {
                    0.5
                } else {
                    (number - low) / (high - low)
                }
            }
        }
    }
}
