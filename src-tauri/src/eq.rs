//! 10-band graphic equalizer.
//!
//! Plain RBJ biquads in transposed direct form II, one set of states per channel.
//! Bands at 0 dB are skipped, and a disabled EQ costs nothing but a branch.

use serde::Deserialize;

pub const BANDS: [f32; 10] = [32.0, 64.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0];
const MAX_DB: f32 = 12.0;
const PEAK_Q: f32 = 1.41;
const SHELF_Q: f32 = 0.71;

#[derive(Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EqSettings {
    pub enabled: bool,
    pub preamp: f32,
    pub gains: Vec<f32>,
}

#[derive(Clone, Copy, Default)]
struct Coeffs {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
}

#[derive(Clone, Copy, Default)]
struct State {
    z1: f32,
    z2: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    LowShelf,
    Peak,
    HighShelf,
}

fn design(kind: Kind, freq: f32, db: f32, rate: f32) -> Coeffs {
    let a = 10f32.powf(db / 40.0);
    let w0 = std::f32::consts::TAU * freq / rate;
    let (sin, cos) = w0.sin_cos();
    let q = if kind == Kind::Peak { PEAK_Q } else { SHELF_Q };
    let alpha = sin / (2.0 * q);

    let (b0, b1, b2, a0, a1, a2) = match kind {
        Kind::Peak => (
            1.0 + alpha * a,
            -2.0 * cos,
            1.0 - alpha * a,
            1.0 + alpha / a,
            -2.0 * cos,
            1.0 - alpha / a,
        ),
        Kind::LowShelf => {
            let k = 2.0 * a.sqrt() * alpha;
            (
                a * ((a + 1.0) - (a - 1.0) * cos + k),
                2.0 * a * ((a - 1.0) - (a + 1.0) * cos),
                a * ((a + 1.0) - (a - 1.0) * cos - k),
                (a + 1.0) + (a - 1.0) * cos + k,
                -2.0 * ((a - 1.0) + (a + 1.0) * cos),
                (a + 1.0) + (a - 1.0) * cos - k,
            )
        }
        Kind::HighShelf => {
            let k = 2.0 * a.sqrt() * alpha;
            (
                a * ((a + 1.0) + (a - 1.0) * cos + k),
                -2.0 * a * ((a - 1.0) + (a + 1.0) * cos),
                a * ((a + 1.0) + (a - 1.0) * cos - k),
                (a + 1.0) - (a - 1.0) * cos + k,
                2.0 * ((a - 1.0) - (a + 1.0) * cos),
                (a + 1.0) - (a - 1.0) * cos - k,
            )
        }
    };
    Coeffs { b0: b0 / a0, b1: b1 / a0, b2: b2 / a0, a1: a1 / a0, a2: a2 / a0 }
}

pub struct Equalizer {
    rate: f32,
    channels: usize,
    enabled: bool,
    preamp: f32,
    /// Active filters only (bands set to 0 dB are left out).
    filters: Vec<Coeffs>,
    /// `filters.len() * channels` states, laid out channel-major.
    states: Vec<State>,
}

impl Equalizer {
    pub fn new(rate: u32, channels: u16) -> Self {
        Self {
            rate: rate as f32,
            channels: channels.max(1) as usize,
            enabled: false,
            preamp: 1.0,
            filters: Vec::new(),
            states: Vec::new(),
        }
    }

    pub fn set(&mut self, s: &EqSettings) {
        self.enabled = s.enabled;
        self.preamp = 10f32.powf(s.preamp.clamp(-MAX_DB, MAX_DB) / 20.0);
        let nyquist = self.rate * 0.45;
        let last = BANDS.len() - 1;
        let filters: Vec<Coeffs> = BANDS
            .iter()
            .enumerate()
            .filter_map(|(i, &f)| {
                let db = s.gains.get(i).copied().unwrap_or(0.0).clamp(-MAX_DB, MAX_DB);
                if db.abs() < 0.05 || f >= nyquist {
                    return None;
                }
                let kind = match i {
                    0 => Kind::LowShelf,
                    i if i == last => Kind::HighShelf,
                    _ => Kind::Peak,
                };
                Some(design(kind, f, db, self.rate))
            })
            .collect();
        // Keep the filter memory when only the gains move, so dragging a slider doesn't click.
        if filters.len() != self.filters.len() {
            self.states = vec![State::default(); filters.len() * self.channels];
        }
        self.filters = filters;
    }

    pub fn reset(&mut self) {
        self.states.iter_mut().for_each(|s| *s = State::default());
    }

    #[inline]
    pub fn process(&mut self, x: f32, channel: usize) -> f32 {
        if !self.enabled {
            return x;
        }
        let n = self.filters.len();
        let states = &mut self.states[channel * n..channel * n + n];
        let mut y = x * self.preamp;
        for (c, st) in self.filters.iter().zip(states.iter_mut()) {
            let out = c.b0 * y + st.z1;
            st.z1 = c.b1 * y - c.a1 * out + st.z2;
            st.z2 = c.b2 * y - c.a2 * out;
            y = out;
        }
        y
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gain_at(eq: &mut Equalizer, freq: f32) -> f32 {
        let rate = eq.rate;
        eq.reset();
        let n = (rate * 0.5) as usize;
        let mut peak = 0f32;
        for i in 0..n {
            let x = (std::f32::consts::TAU * freq * i as f32 / rate).sin();
            let y = eq.process(x, 0);
            if i > n / 2 {
                peak = peak.max(y.abs());
            }
        }
        20.0 * peak.log10()
    }

    fn settings(gains: [f32; 10], preamp: f32) -> EqSettings {
        EqSettings { enabled: true, preamp, gains: gains.to_vec() }
    }

    #[test]
    fn flat_is_transparent() {
        let mut eq = Equalizer::new(48000, 2);
        eq.set(&settings([0.0; 10], 0.0));
        assert!(eq.filters.is_empty());
        assert_eq!(eq.process(0.5, 1), 0.5);
    }

    #[test]
    fn disabled_is_bypassed() {
        let mut eq = Equalizer::new(44100, 2);
        let mut s = settings([6.0; 10], -6.0);
        s.enabled = false;
        eq.set(&s);
        assert_eq!(eq.process(0.25, 0), 0.25);
    }

    #[test]
    fn boost_hits_its_band_only() {
        let mut eq = Equalizer::new(48000, 1);
        let mut g = [0.0; 10];
        g[5] = 6.0; // 1 kHz
        eq.set(&settings(g, 0.0));
        let at_band = gain_at(&mut eq, 1000.0);
        let far = gain_at(&mut eq, 125.0);
        assert!((at_band - 6.0).abs() < 0.5, "1 kHz: {at_band} dB");
        assert!(far.abs() < 0.5, "125 Hz: {far} dB");
    }

    #[test]
    fn shelves_and_preamp() {
        let mut eq = Equalizer::new(44100, 1);
        let mut g = [0.0; 10];
        g[0] = -6.0;
        eq.set(&settings(g, -3.0));
        let low = gain_at(&mut eq, 20.0);
        let mid = gain_at(&mut eq, 2000.0);
        assert!((low + 9.0).abs() < 1.0, "20 Hz: {low} dB");
        assert!((mid + 3.0).abs() < 0.3, "2 kHz: {mid} dB");
    }

    #[test]
    fn bands_above_nyquist_are_dropped() {
        let mut eq = Equalizer::new(22050, 1);
        let mut g = [0.0; 10];
        g[9] = 6.0;
        eq.set(&settings(g, 0.0));
        assert!(eq.filters.is_empty());
    }
}
