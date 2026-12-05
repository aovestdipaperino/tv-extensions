// (C) 2026 - Enzo Lombardi

//! The raised button, `T3DButton` (`t3dbutt.cpp`).
//!
//! `T3DButton` is an add-on class written in the style of Turbo Vision 2.0,
//! not part of Borland's library itself.
//!
//! A turbo-vision [`Button`] does the work: keys, the dialog's default
//! button, the mouse. [`Button3D`] only draws it the original's way.
//!
//! # Layout
//!
//! The button is three rows tall. The top row has light edges and the
//! bottom row dark ones, drawn as a single-line box; the label sits on the
//! middle row. A focused button gets a double-line box. There is no shadow.
//! Held down, the light and dark edges swap. [`set_press_animation`]
//! controls how long the pressed look flashes after a key press; tests set
//! it to [`Duration::ZERO`].
//!
//! [`set_press_animation`]: turbo_vision::views::button::set_press_animation
//! [`Duration::ZERO`]: std::time::Duration::ZERO

use turbo_vision::core::command::{CM_GRAB_DEFAULT, CM_RELEASE_DEFAULT, CommandId};
use turbo_vision::core::draw::DrawBuffer;
use turbo_vision::core::event::{Event, EventType};
use turbo_vision::core::geometry::Rect;
use turbo_vision::core::palette::{Attr, Palette};
use turbo_vision::terminal::Terminal;
use turbo_vision::views::button::Button;
use turbo_vision::views::view::{View, ViewCore, write_line_to_terminal};

/// `C3DBUTTON`: the button's colours in the dialog palette (frame
/// passive, frame active twice, disabled button, label shortcut, frame
/// passive).
const PALETTE: &[u8] = &[1, 2, 2, 13, 9, 1];

/// `BUTTONSELECT`: corners, sides, then top and bottom, for the focused
/// button.
const FRAME_SELECTED: [char; 8] = ['╔', '╗', '╚', '╝', '║', '║', '═', '═'];

/// `BUTTONNORMAL` and `BUTTONPRESS`, which are the same.
const FRAME_NORMAL: [char; 8] = ['┌', '┐', '└', '┘', '│', '│', '─', '─'];

/// A button drawn as the original's `T3DButton`.
///
/// It behaves as the turbo-vision [`Button`] it holds. [`View::as_any`]
/// returns that inner button because the dialog finds its default button
/// by downcasting to `Button`, so Enter presses a default `Button3D` and the
/// dialog closes on its command as on any button's.
pub struct Button3D {
    inner: Button,
    title: String,
    is_default: bool,
    /// The original `amDefault`: this button answers Enter.
    acting_default: bool,
}

impl std::fmt::Debug for Button3D {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Button3D")
            .field("title", &self.title)
            .field("command", &self.inner.command())
            .field("is_default", &self.is_default)
            .finish_non_exhaustive()
    }
}

impl Button3D {
    /// A button filling `bounds`, three rows tall, with `title` centred inside.
    #[must_use]
    pub fn new(bounds: Rect, title: &str, command: CommandId, is_default: bool) -> Self {
        Self {
            inner: Button::new(bounds, title, command, is_default),
            title: title.to_owned(),
            is_default,
            acting_default: is_default,
        }
    }

    /// The colours of the label: text and shortcut (`getColor(0x0303)`
    /// when focused or the acting default, `0x0501` otherwise, `0x0404`
    /// when disabled).
    fn label_colours(&self) -> (Attr, Attr) {
        let (text, shortcut) = if self.inner.is_disabled() {
            (4, 4)
        } else if self.is_focused() || self.acting_default {
            (3, 3)
        } else {
            (1, 5)
        };
        (self.map_color(text), self.map_color(shortcut))
    }

    /// The bottom row is part of the button, as `T3DButton` tested the
    /// whole extent; the inner button leaves out its shadow row, so a
    /// mouse event there is passed on as one on the row above.
    fn lift_bottom_row(&self, event: &mut Event) {
        let mouse = matches!(
            event.what,
            EventType::MouseDown | EventType::MouseUp | EventType::MouseMove
        );
        let bottom = self.extent().b.y - 1;
        if mouse && bottom > 0 && event.mouse.pos.y == bottom {
            let x = event.mouse.pos.x;
            if (0..self.extent().b.x).contains(&x) {
                event.mouse.pos.y = bottom - 1;
            }
        }
    }
}

impl View for Button3D {
    fn core(&self) -> &ViewCore {
        self.inner.core()
    }

    fn core_mut(&mut self) -> &mut ViewCore {
        self.inner.core_mut()
    }

    fn draw(&mut self, terminal: &mut Terminal) {
        let width = usize::try_from(self.extent().b.x).unwrap_or(0);
        let height = usize::try_from(self.extent().b.y).unwrap_or(0);
        if width < 2 || height < 2 {
            return;
        }
        let frame = if self.is_focused() {
            FRAME_SELECTED
        } else {
            FRAME_NORMAL
        };
        // `color2`: light top and left edges, dark bottom and right
        // ones; held down, the other way round.
        let (light, dark) = if self.inner.is_down() {
            (self.map_color(1), self.map_color(2))
        } else {
            (self.map_color(2), self.map_color(1))
        };
        let right = width - 1;
        let last = i16::try_from(height - 1).unwrap_or(i16::MAX);

        let mut buf = DrawBuffer::new(width);
        buf.move_char(0, frame[6], light, width);
        buf.put_char(0, frame[0], light);
        buf.put_char(right, frame[1], dark);
        write_line_to_terminal(terminal, 0, 0, &buf);

        let mut buf = DrawBuffer::new(width);
        buf.move_char(0, frame[7], dark, width);
        buf.put_char(right, frame[3], dark);
        buf.put_char(0, frame[2], light);
        write_line_to_terminal(terminal, 0, last, &buf);

        let mut side = DrawBuffer::new(width);
        side.move_char(0, ' ', light, width);
        side.put_char(0, frame[4], light);
        side.put_char(right, frame[5], dark);
        for y in 1..last {
            write_line_to_terminal(terminal, 0, y, &side);
        }

        // `draw3DTitle`: the label row is the middle one.
        let inner_width = width - 2;
        let (text, shortcut) = self.label_colours();
        let shown = self.title.chars().filter(|&c| c != '~').count();
        let start = inner_width.saturating_sub(shown) / 2;
        let mut label = DrawBuffer::new(inner_width);
        label.move_char(0, ' ', text, inner_width);
        label.move_str_with_shortcut(start, &self.title, text, shortcut);
        let row = i16::try_from(height / 2).unwrap_or(0);
        write_line_to_terminal(terminal, 1, row, &label);
    }

    fn handle_event(&mut self, event: &mut Event) {
        if event.what == EventType::Broadcast {
            if event.command == CM_GRAB_DEFAULT {
                self.acting_default = self.is_focused();
            } else if event.command == CM_RELEASE_DEFAULT {
                self.acting_default = self.is_default;
            }
        }
        self.lift_bottom_row(event);
        self.inner.handle_event(event);
    }

    fn can_focus(&self) -> bool {
        self.inner.can_focus()
    }

    fn set_focus(&mut self, focused: bool) {
        self.inner.set_focus(focused);
        self.acting_default = focused || self.is_default;
    }

    fn get_palette(&self) -> Option<Palette> {
        Some(Palette::from_slice(PALETTE))
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self.inner.as_any()
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self.inner.as_any_mut()
    }
}
