// (C) 2026 - Enzo Lombardi

//! The screen saver, covering the screen with boxes until a key is pressed.
//!
//! [`run_screen_saver`] draws a box holding the caller's text in a random
//! colour at a random place every few hundredths of a second, until a key is
//! pressed. The key is swallowed and the screen redrawn.
//!
//! The saver was an application's own, not part of Turbo Vision 2.0.
//!
//! Deciding when to start is up to the caller: count the time without input
//! and call it from your idle handler once it exceeds your delay (the
//! application it comes from waited a minute).

use std::time::{SystemTime, UNIX_EPOCH};

use turbo_vision::app::Application;
use turbo_vision::core::draw::DrawBuffer;
use turbo_vision::core::event::EventType;
use turbo_vision::core::palette::Attr;
use turbo_vision::terminal::Terminal;
use turbo_vision::views::view::write_line_to_terminal;

/// Blanks on each side of the text inside a box.
const PADDING: usize = 3;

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
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(1, |elapsed| elapsed.as_nanos());
        Self::new(u64::try_from(nanos & u128::from(u64::MAX)).unwrap_or(1))
    }

    /// A number from 0 to `n - 1`; 0 when `n` is 0.
    pub(crate) fn below(&mut self, n: u16) -> u16 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        if n == 0 {
            return 0;
        }
        u16::try_from(self.0 % u64::from(n)).unwrap_or(0)
    }
}

/// The box's width: the text plus its padding.
fn box_width(text: &str) -> i16 {
    i16::try_from(text.chars().count() + 2 * PADDING).unwrap_or(i16::MAX)
}

/// Where and in which colour the next box goes on a `width` x `height`
/// screen: its top-left corner and a DOS attribute without the bright
/// foreground bit (`random(256) & 0xF7`).
///
/// With a 14 wide box on 80 x 25 the corner is at most (64, 21).
pub(crate) fn place_box(rng: &mut Rng, width: i16, height: i16, box_width: i16) -> (i16, i16, u8) {
    let columns = u16::try_from(width.saturating_sub(box_width) - 1)
        .unwrap_or(1)
        .max(1);
    let rows = u16::try_from(height - 3).unwrap_or(1).max(1);
    let x = i16::try_from(rng.below(columns)).unwrap_or(0);
    let y = i16::try_from(rng.below(rows)).unwrap_or(0);
    let attr = u8::try_from(rng.below(256)).unwrap_or(0) & 0xF7;
    (x, y, attr)
}

/// Draws one box holding `text` at `(x, y)` in `attr` straight on the
/// terminal: the text between a blank row above and below it.
pub(crate) fn draw_box(terminal: &mut Terminal, x: i16, y: i16, attr: u8, text: &str) {
    let attr = Attr::from_u8(attr);
    let blank = " ".repeat(usize::try_from(box_width(text)).unwrap_or(0));
    let middle = format!("{}{text}{}", " ".repeat(PADDING), " ".repeat(PADDING));
    for (row, line) in (0_i16..).zip([&blank, &middle, &blank]) {
        let mut buf = DrawBuffer::new(line.chars().count());
        buf.move_str(0, line, attr);
        write_line_to_terminal(terminal, x, y + row, &buf);
    }
}

/// Covers the screen with boxes holding `text` until a key is pressed.
///
/// Blocks, drawing a box before every poll, so a key already queued still
/// shows one box. The key is swallowed (other events are dropped) and the
/// whole screen is redrawn afterwards. Also returns when the terminal is
/// gone. Call it from your idle handler after your delay without input.
///
/// A host-driven application never runs a nested event loop, so under one
/// this returns at once and draws nothing, as `exec_view` does with
/// `CM_CANCEL`.
pub fn run_screen_saver(app: &mut Application, text: &str) {
    if app.is_host_driven() {
        return;
    }
    let mut rng = Rng::from_clock();
    let width_of_box = box_width(text);
    loop {
        let (width, height) = app.terminal.size();
        let (x, y, attr) = place_box(&mut rng, width, height, width_of_box);
        draw_box(&mut app.terminal, x, y, attr, text);
        // A failed flush only loses a box.
        let _ = app.terminal.flush();
        match app.poll_event_or_quit() {
            Some(event) if event.what == EventType::Keyboard => break,
            Some(_) | None if app.running => {}
            Some(_) | None => break,
        }
    }
    app.needs_redraw();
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
