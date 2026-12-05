// (C) 2026 - Enzo Lombardi

//! Turbo Vision 2.0's static text, as `TStaticText::draw` lays it out.
//!
//! Words wrap at the width, `\n` breaks a line, and a line starting with
//! `\x03` is centred up to the next `\n`.
//!
//! This differs from core's `StaticText`, which wraps and aligns by its own
//! rules; [`Text`] reproduces the original's output cell for cell.

use turbo_vision::core::draw::DrawBuffer;
use turbo_vision::core::event::Event;
use turbo_vision::core::geometry::Rect;
use turbo_vision::core::palette::Palette;
use turbo_vision::terminal::Terminal;
use turbo_vision::views::view::{View, ViewCore, write_line_to_terminal};

/// `cpStaticText`: the dialog's static text colour.
const PALETTE: &[u8] = &[6];

/// The mark that centres a line.
pub const CENTRE: char = '\x03';

/// Text laid out as the original's `TStaticText`.
#[derive(Debug)]
pub struct Text {
    core: ViewCore,
    text: String,
}

impl Text {
    /// Creates `text` in `bounds`.
    #[must_use]
    pub fn new(bounds: Rect, text: &str) -> Self {
        Self {
            core: ViewCore::new(bounds),
            text: text.to_owned(),
        }
    }
}

/// Lays out `text` in `width` by `height` cells as `TStaticText::draw` does.
///
/// Each row is the column it starts at and its characters.
#[must_use]
pub fn layout(text: &str, width: usize, height: usize) -> Vec<(usize, String)> {
    // The original's names: `s`, `l`, `p`, `i` and `j` are `chars`, `len`,
    // `pos`, `first` and `cut`.
    let chars: Vec<char> = text.chars().collect();
    let len = chars.len();
    let mut pos = 0;
    let mut center = false;
    let mut rows = Vec::new();
    for _ in 0..height {
        if pos >= len {
            rows.push((0, String::new()));
            continue;
        }
        if chars[pos] == CENTRE {
            center = true;
            pos += 1;
        }
        let first = pos;
        let mut cut;
        loop {
            cut = pos;
            while pos < len && chars[pos] == ' ' {
                pos += 1;
            }
            while pos < len && chars[pos] != ' ' && chars[pos] != '\n' {
                pos += 1;
            }
            if !(pos < len && pos < first + width && chars[pos] != '\n') {
                break;
            }
        }
        if pos > first + width {
            pos = if cut > first { cut } else { first + width };
        }
        let start = if center {
            (width + first).saturating_sub(pos) / 2
        } else {
            0
        };
        rows.push((start, chars[first..pos].iter().collect()));
        while pos < len && chars[pos] == ' ' {
            pos += 1;
        }
        if pos < len && chars[pos] == '\n' {
            center = false;
            pos += 1;
        }
    }
    rows
}

impl View for Text {
    fn core(&self) -> &ViewCore {
        &self.core
    }

    fn core_mut(&mut self) -> &mut ViewCore {
        &mut self.core
    }

    fn draw(&mut self, terminal: &mut Terminal) {
        let width = usize::try_from(self.extent().b.x).unwrap_or(0);
        let height = usize::try_from(self.extent().b.y).unwrap_or(0);
        let colour = self.map_color(1);
        for (y, (start, line)) in (0_i16..).zip(layout(&self.text, width, height)) {
            let mut buf = DrawBuffer::new(width);
            buf.move_char(0, ' ', colour, width);
            buf.move_str(start, &line, colour);
            write_line_to_terminal(terminal, 0, y, &buf);
        }
    }

    fn handle_event(&mut self, _event: &mut Event) {}

    fn get_palette(&self) -> Option<Palette> {
        Some(Palette::from_slice(PALETTE))
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str, width: usize, height: usize) -> Vec<(usize, String)> {
        layout(text, width, height)
    }

    #[test]
    fn words_wrap_at_the_width() {
        assert_eq!(
            lines("The backup already exists", 10, 3),
            [
                (0, "The backup".to_owned()),
                (0, "already".to_owned()),
                (0, "exists".to_owned())
            ]
        );
    }

    #[test]
    fn a_marked_line_is_centred_until_the_line_break() {
        assert_eq!(
            lines("\n\x03Today\n\nESC", 10, 4),
            [
                (0, String::new()),
                (2, "Today".to_owned()),
                (0, String::new()),
                (0, "ESC".to_owned())
            ]
        );
    }

    #[test]
    fn a_word_longer_than_the_width_is_cut() {
        assert_eq!(
            lines("abcdefghijkl x", 5, 3),
            [
                (0, "abcde".to_owned()),
                (0, "fghij".to_owned()),
                (0, "kl x".to_owned())
            ]
        );
    }
}
