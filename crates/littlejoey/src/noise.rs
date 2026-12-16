//! White noise made in Rust (design handover §11: white, pink, brown, a shush and a heartbeat, made from noise
//! shaping; no sound files, nothing online). 16-bit mono at [`RATE`], filled a block at a time, gently quiet.
//!
//! ```
//! use littlejoey::noise::{Kind, Noise};
//! let mut n = Noise::new(Kind::Pink, 1);
//! let mut block = [0i16; 480];
//! n.fill(&mut block);
//! assert!(block.iter().any(|s| *s != 0));
//! ```

/// The sample rate.
pub const RATE: u32 = 48_000;

/// Which sound.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// White noise.
    White,
    /// Pink noise (softer, like rain).
    Pink,
    /// Brown noise (deep, like a fan).
    Brown,
    /// A shush that rises and falls.
    Shush,
    /// A heartbeat.
    Heart,
}

impl Kind {
    /// From its name (`white`, `pink`, `brown`, `shush`, `heart`).
    pub fn from_key(k: &str) -> Option<Kind> {
        Some(match k {
            "white" => Kind::White,
            "pink" => Kind::Pink,
            "brown" => Kind::Brown,
            "shush" => Kind::Shush,
            "heart" => Kind::Heart,
            _ => return None,
        })
    }

    /// Every sound, with its word key.
    pub fn all() -> [(&'static str, &'static str); 5] {
        [
            ("white", "lj_noise_white"),
            ("pink", "lj_noise_pink"),
            ("brown", "lj_noise_brown"),
            ("shush", "lj_noise_shush"),
            ("heart", "lj_noise_heart"),
        ]
    }
}

/// A noise being made.
#[derive(Debug, Clone)]
pub struct Noise {
    kind: Kind,
    seed: u64,
    pink: [f64; 3],
    brown: f64,
    t: u64,
}

impl Noise {
    /// A new noise (`seed` only changes the grain).
    pub fn new(kind: Kind, seed: u64) -> Noise {
        Noise {
            kind,
            seed: seed | 1,
            pink: [0.0; 3],
            brown: 0.0,
            t: 0,
        }
    }

    fn white(&mut self) -> f64 {
        // xorshift64*
        self.seed ^= self.seed >> 12;
        self.seed ^= self.seed << 25;
        self.seed ^= self.seed >> 27;
        let v = self.seed.wrapping_mul(0x2545_F491_4F6C_DD1D);
        (v >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
    }

    fn next(&mut self) -> f64 {
        let w = self.white();
        self.t += 1;
        let secs = self.t as f64 / f64::from(RATE);
        match self.kind {
            Kind::White => w * 0.25,
            Kind::Pink => {
                // three poles: a fair pink
                self.pink[0] = 0.997 * self.pink[0] + w * 0.029_591;
                self.pink[1] = 0.985 * self.pink[1] + w * 0.032_534;
                self.pink[2] = 0.950 * self.pink[2] + w * 0.048_056;
                (self.pink[0] + self.pink[1] + self.pink[2] + w * 0.05) * 1.6
            }
            Kind::Brown => {
                self.brown = (self.brown + w * 0.02).clamp(-1.0, 1.0) * 0.998;
                self.brown * 0.9
            }
            Kind::Shush => {
                // a shush every 2 seconds, soft at both ends
                let phase = (secs % 2.0) / 2.0;
                let swell = (std::f64::consts::PI * phase).sin().powi(2);
                self.pink[0] = 0.6 * self.pink[0] + w * 0.4;
                (w - self.pink[0]) * 0.35 * (0.2 + 0.8 * swell)
            }
            Kind::Heart => {
                // lub-dub at 70 beats a minute: two low thumps from shaped noise
                let beat = secs % (60.0 / 70.0);
                let thump = |at: f64, len: f64| {
                    let x = (beat - at) / len;
                    if (0.0..1.0).contains(&x) {
                        (std::f64::consts::PI * x).sin()
                    } else {
                        0.0
                    }
                };
                self.brown = (self.brown + w * 0.05).clamp(-1.0, 1.0) * 0.99;
                let env = thump(0.0, 0.12) + 0.7 * thump(0.25, 0.1);
                (self.brown * 0.8 + (2.0 * std::f64::consts::PI * 50.0 * secs).sin() * 0.4) * env
            }
        }
    }

    /// Fills `out` with the next samples.
    pub fn fill(&mut self, out: &mut [i16]) {
        for s in out.iter_mut() {
            *s = (self.next().clamp(-1.0, 1.0) * 20_000.0) as i16;
        }
    }
}

/// The stop timer's choices, in minutes (0: until stopped).
pub const STOP_AFTER: [i64; 5] = [15, 30, 45, 60, 0];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sound_is_audible_and_never_clips() {
        for (k, _) in Kind::all() {
            let mut n = Noise::new(Kind::from_key(k).unwrap_or(Kind::White), 7);
            let mut block = vec![0i16; RATE as usize];
            n.fill(&mut block);
            let loud = block.iter().map(|s| i32::from(*s).abs()).max().unwrap_or(0);
            assert!(loud > 500, "{k} is too quiet: {loud}");
            assert!(loud <= 20_000, "{k}");
        }
        assert_eq!(Kind::from_key("techno"), None);
    }
}
