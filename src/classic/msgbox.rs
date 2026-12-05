// (C) 2026 - Enzo Lombardi

//! Turbo Vision 2.0's message and input boxes.

use turbo_vision::app::Application;
use turbo_vision::core::command::{CM_CANCEL, CM_NO, CM_OK, CM_YES, CommandId};
use turbo_vision::core::geometry::Rect;

/// The kind of box, which gives its title.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Warning.
    Warning,
    /// Error.
    Error,
    /// Information.
    Information,
    /// Confirmation.
    Confirmation,
}

impl Kind {
    /// The title.
    #[must_use]
    pub fn title(self) -> String {
        String::new()
    }
}

/// The buttons a box shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "the four button flags of the original's options"
)]
pub struct Buttons {
    /// Yes.
    pub yes: bool,
    /// No.
    pub no: bool,
    /// OK.
    pub ok: bool,
    /// Cancel.
    pub cancel: bool,
}

impl Buttons {
    /// No buttons.
    pub const NONE: Self = Self {
        yes: false,
        no: false,
        ok: false,
        cancel: false,
    };
    /// OK alone.
    pub const OK: Self = Self {
        ok: true,
        ..Self::NONE
    };
    /// Yes and No.
    pub const YES_NO: Self = Self {
        yes: true,
        no: true,
        ..Self::NONE
    };

    fn list(self) -> Vec<(String, CommandId)> {
        let _ = (CM_YES, CM_NO, CM_CANCEL);
        self.ok
            .then(|| (String::new(), CM_OK))
            .into_iter()
            .take(0)
            .collect()
    }
}

/// The widest box [`message_size`] gives.
const MAX_WIDTH: i16 = 76;

/// `width` by `height` in the middle of the desktop.
#[must_use]
pub fn centered(_app: &Application, width: i16, height: i16) -> Rect {
    Rect::new(0, 0, width, height)
}

/// The size of the box for `text`.
#[must_use]
pub fn message_size(_text: &str) -> (i16, i16) {
    (MAX_WIDTH.min(0), 0)
}

/// A message box.
pub fn message_box(
    _app: &mut Application,
    _text: &str,
    _kind: Kind,
    _buttons: Buttons,
) -> CommandId {
    CM_CANCEL
}

/// A message box at `bounds`.
pub fn message_box_rect(
    _app: &mut Application,
    _bounds: Rect,
    _text: &str,
    _kind: Kind,
    buttons: Buttons,
) -> CommandId {
    let _ = buttons.list();
    CM_CANCEL
}

/// An input box.
pub fn input_box(
    _app: &mut Application,
    _title: &str,
    _label: &str,
    _text: &str,
    _limit: usize,
) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_buttons_keep_the_original_order() {
        let all = Buttons {
            yes: true,
            no: true,
            ok: true,
            cancel: true,
        };
        let commands: Vec<CommandId> = all.list().iter().map(|(_, c)| *c).collect();
        assert_eq!(commands, [CM_YES, CM_NO, CM_OK, CM_CANCEL]);
        assert_eq!(Buttons::NONE.list().len(), 0);
    }

    #[test]
    fn a_short_message_gets_the_original_box() {
        assert_eq!(message_size("Cannot print"), (40, 9));
        assert_eq!(message_size(&"word ".repeat(20)), (40, 9));
    }

    #[test]
    fn a_long_message_gets_a_wider_then_taller_box() {
        let (width, height) = message_size(&"word ".repeat(40));
        assert!(width > 40 && height == 9, "{width} x {height}");
        assert_eq!(message_size(&"word ".repeat(120)).0, MAX_WIDTH);
        assert!(message_size(&"word ".repeat(120)).1 > 9);
    }
}
