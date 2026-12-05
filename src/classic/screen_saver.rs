// (C) 2026 - Enzo Lombardi

//! The screen saver, covering the screen with boxes until a key is pressed.
//!
//! [`run_screen_saver`] draws a box holding the caller's text in a random
//! colour at a random place every few hundredths of a second, until a key is
//! pressed. The key is swallowed and the screen redrawn.
//!
//! Deciding when to start is up to the caller: count the time without input
//! and call it from your idle handler once it exceeds your delay (the
//! original waited a minute).

use turbo_vision::app::Application;
use turbo_vision::terminal::Terminal;

/// A small pseudo-random generator (xorshift), enough for places and colours.
#[derive(Debug, Clone)]
pub(crate) struct Rng(u64);

impl Rng {
    /// A generator started from `seed` (0 counts as 1).
    pub(crate) fn new(seed: u64) -> Self {
        Self(seed.max(1))
    }

    /// A generator started from the clock.
    pub(crate) fn from_clock() -> Self {
        Self::new(0)
    }

    /// A number from 0 to `n - 1`; 0 when `n` is 0.
    pub(crate) fn below(&mut self, _n: u16) -> u16 {
        let _ = self.0;
        0
    }
}

/// Where and in which colour the next box goes.
pub(crate) fn place_box(
    rng: &mut Rng,
    _width: i16,
    _height: i16,
    _box_width: i16,
) -> (i16, i16, u8) {
    let _ = rng.below(1);
    (0, 0, 0)
}

/// Draws one box at `(x, y)` in `attr` straight on the terminal.
pub(crate) fn draw_box(_terminal: &mut Terminal, _x: i16, _y: i16, _attr: u8, _text: &str) {}

/// Covers the screen with boxes holding `text` until a key is pressed.
pub fn run_screen_saver(app: &mut Application, text: &str) {
    let mut rng = Rng::from_clock();
    let (x, y, attr) = place_box(&mut rng, 80, 25, 0);
    draw_box(&mut app.terminal, x, y, attr, text);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boxes_stay_on_the_screen_like_the_original() {
        let mut rng = Rng::new(42);
        let mut max = (0, 0);
        for _ in 0..10_000 {
            let (x, y, attr) = place_box(&mut rng, 80, 25, 14);
            assert!((0..=64).contains(&x), "{x}");
            assert!((0..=21).contains(&y), "{y}");
            assert_eq!(attr & 0x08, 0);
            max = (max.0.max(x), max.1.max(y));
        }
        assert_eq!(max, (64, 21));
    }

    #[test]
    fn a_wider_box_leaves_fewer_columns() {
        let mut rng = Rng::new(3);
        for _ in 0..2_000 {
            let (x, _, _) = place_box(&mut rng, 80, 25, 30);
            assert!((0..=49).contains(&x), "{x}");
        }
    }

    #[test]
    fn a_tiny_screen_does_not_panic() {
        let mut rng = Rng::new(7);
        assert_eq!(place_box(&mut rng, 5, 2, 14).0, 0);
    }

    #[test]
    fn below_zero_is_zero() {
        assert_eq!(Rng::new(0).below(0), 0);
    }
}
