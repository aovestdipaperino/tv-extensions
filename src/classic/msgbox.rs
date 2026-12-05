// (C) 2026 - Enzo Lombardi

//! Turbo Vision 2.0's message and input boxes: `messageBox` and `inputBox`.
//!
//! They differ from turbo-vision's own: the text starts on the second row,
//! the buttons are ten columns wide on the third row from the bottom, and no
//! button is the default, so Enter presses the focused one (the first at
//! the start). Titles and button labels are turbo-vision's translated texts
//! (`msgbox-warning` and the like, `button-yes` and the like), so they follow
//! its locale. The label of [`input_box`] is core's `Label`, not a classic
//! one.

use turbo_vision::app::{Application, ModalTick};
use turbo_vision::core::command::{CM_CANCEL, CM_NO, CM_OK, CM_YES, CommandId};
use turbo_vision::core::geometry::Rect;
use turbo_vision::i18n::tr;
use turbo_vision::views::button::Button;
use turbo_vision::views::dialog::Dialog;
use turbo_vision::views::input_line::InputLine;
use turbo_vision::views::label::Label;
use turbo_vision::views::{GroupLike, View};

use super::text::{self, Text};

/// The kind of box, which gives its title (`mfWarning` .. `mfConfirmation`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The warning title.
    Warning,
    /// The error title.
    Error,
    /// The information title.
    Information,
    /// The confirmation title.
    Confirmation,
}

impl Kind {
    /// The title, in the current locale (turbo-vision's `msgbox-…` texts).
    #[must_use]
    pub fn title(self) -> String {
        tr(match self {
            Self::Warning => "msgbox-warning",
            Self::Error => "msgbox-error",
            Self::Information => "msgbox-information",
            Self::Confirmation => "msgbox-confirm",
        })
    }
}

/// The buttons a box shows (`mfYesButton` .. `mfCancelButton`).
///
/// They come in the original's order: Yes, No, OK, Cancel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "the four button flags of the original's options"
)]
pub struct Buttons {
    /// Yes, answering `cmYes`.
    pub yes: bool,
    /// No, answering `cmNo`.
    pub no: bool,
    /// OK, answering `cmOK`.
    pub ok: bool,
    /// Cancel, answering `cmCancel`.
    pub cancel: bool,
}

impl Buttons {
    /// No buttons: the box only closes with Esc.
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
    /// OK and Cancel (`mfOKCancel`).
    pub const OK_CANCEL: Self = Self {
        ok: true,
        cancel: true,
        ..Self::NONE
    };
    /// Yes, No and Cancel (`mfYesNoCancel`).
    pub const YES_NO_CANCEL: Self = Self {
        yes: true,
        no: true,
        cancel: true,
        ..Self::NONE
    };

    /// The chosen buttons as (title, command).
    fn list(self) -> Vec<(String, CommandId)> {
        [
            (self.yes, "button-yes", CM_YES),
            (self.no, "button-no", CM_NO),
            (self.ok, "button-ok", CM_OK),
            (self.cancel, "button-cancel", CM_CANCEL),
        ]
        .into_iter()
        .filter(|(on, _, _)| *on)
        .map(|(_, id, command)| (tr(id), command))
        .collect()
    }
}

/// The size of `messageBox`.
const MESSAGE_SIZE: (i16, i16) = (40, 9);
/// The size of `inputBox`.
const INPUT_SIZE: (i16, i16) = (60, 8);
/// A message box button's size.
const BUTTON_SIZE: (i16, i16) = (10, 2);

/// A `width` by `height` box in the middle of the desktop.
///
/// The original centred its boxes there.
#[must_use]
pub fn centered(app: &Application, width: i16, height: i16) -> Rect {
    let desktop = app.desktop.bounds();
    let x = desktop.a.x + (desktop.width() - width) / 2;
    let y = desktop.a.y + (desktop.height() - height) / 2;
    Rect::new(x, y, x + width, y + height)
}

/// `messageBox`: a 40 by 9 box in the middle of the desktop.
///
/// Returns the command of the button pressed, or `CM_CANCEL` for Esc. A
/// longer text gets a box as much wider and then taller as it needs (see
/// [`message_size`]).
pub fn message_box(app: &mut Application, text: &str, kind: Kind, buttons: Buttons) -> CommandId {
    let (width, height) = message_size(text);
    let bounds = centered(app, width, height);
    message_box_rect(app, bounds, text, kind, buttons)
}

/// The widest box [`message_size`] gives.
const MAX_WIDTH: i16 = 76;

/// The size of the box for `text`.
///
/// 40 by 9 when the text fits its 35 by 4 text area, else wider up to 76
/// columns, then taller.
#[must_use]
pub fn message_size(text: &str) -> (i16, i16) {
    let (mut width, mut height) = MESSAGE_SIZE;
    // The text area is TRect(3, 2, size.x - 2, size.y - 3).
    let rows_needed = |width: i16| {
        let area = usize::try_from(width - 5).unwrap_or(0);
        let rows = text::layout(text, area, text.chars().count() + 1);
        rows.iter()
            .rposition(|(_, line)| !line.is_empty())
            .map_or(0, |last| last + 1)
    };
    let room = |height: i16| usize::try_from(height - 5).unwrap_or(0);
    while rows_needed(width) > room(height) && width < MAX_WIDTH {
        width += 2;
    }
    let needed = rows_needed(width);
    while needed > room(height) {
        height += 1;
    }
    (width, height)
}

/// `messageBoxRect`: the box at `bounds` (screen coordinates).
pub fn message_box_rect(
    app: &mut Application,
    bounds: Rect,
    text: &str,
    kind: Kind,
    buttons: Buttons,
) -> CommandId {
    let mut dialog = message_dialog(bounds, text, kind, buttons);
    dialog.execute(app)
}

/// The dialog of [`message_box_rect`]. Places are the original's,
/// measured from the outer corner, less one for the frame.
fn message_dialog(bounds: Rect, text: &str, kind: Kind, buttons: Buttons) -> Dialog {
    let (width, height) = (bounds.width(), bounds.height());
    let mut dialog = Dialog::new(bounds, &kind.title());
    // TRect(3, 2, size.x - 2, size.y - 3).
    dialog.add(Text::new(Rect::new(2, 1, width - 3, height - 4), text));
    let list = buttons.list();
    let count = i16::try_from(list.len()).unwrap_or(0);
    // x starts at -2 and grows by each button's width plus 2.
    let row = count * (BUTTON_SIZE.0 + 2) - 2;
    let mut x = (width - row) / 2;
    for (title, command) in list {
        dialog.add(Button::new(
            Rect::new(
                x - 1,
                height - 4,
                x - 1 + BUTTON_SIZE.0,
                height - 4 + BUTTON_SIZE.1,
            ),
            &title,
            command,
            false,
        ));
        x += BUTTON_SIZE.0 + 2;
    }
    dialog
}

/// The column just past an input field that starts at `x` and takes `limit`
/// characters, cut at the box's right margin; huge limits cannot overflow.
fn field_right(x: i16, limit: usize, width: i16) -> i16 {
    let limit_cols = i16::try_from(limit).unwrap_or(i16::MAX);
    x.saturating_add(limit_cols)
        .saturating_add(2)
        .min(width - 3)
        - 1
}

/// `inputBox`: a 60 by 8 box in the middle of the desktop.
///
/// It has a labelled field of at most `limit` characters, offering `text`.
/// Returns the text on OK, `None` on Cancel or Esc.
pub fn input_box(
    app: &mut Application,
    title: &str,
    label: &str,
    text: &str,
    limit: usize,
) -> Option<String> {
    let bounds = centered(app, INPUT_SIZE.0, INPUT_SIZE.1);
    let (width, height) = (bounds.width(), bounds.height());
    let mut dialog = Dialog::new(bounds, title);
    // The label's width as `strlen`, the `~` markers included.
    let label_len = i16::try_from(label.chars().count()).unwrap_or(0);
    let x = 4_i16.saturating_add(label_len);
    let mut field = InputLine::new(Rect::new(x - 1, 1, field_right(x, limit, width), 2), limit);
    field.set_text(text);
    let field = dialog.add_typed(field);
    let mut caption = Label::new(Rect::new(1, 1, 2 + label_len, 2), label);
    caption.set_link(field.id());
    dialog.add(caption);
    let mut button = Rect::new(width - 25, height - 5, width - 15, height - 3);
    dialog.add(Button::new(button, &tr("button-ok"), CM_OK, true));
    button.a.x += 12;
    button.b.x += 12;
    dialog.add(Button::new(button, &tr("button-cancel"), CM_CANCEL, false));
    dialog.prepare_modal(app);
    dialog.group_mut().focus_by_view_id(field.id());
    let answer = app.execute_modal(&mut dialog, |_, _| ModalTick::Continue);
    if answer == CM_OK {
        dialog.get(field).map(InputLine::get_text)
    } else {
        None
    }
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
    fn the_original_presets_pick_their_buttons() {
        let commands =
            |b: Buttons| -> Vec<CommandId> { b.list().iter().map(|(_, c)| *c).collect() };
        assert_eq!(commands(Buttons::OK_CANCEL), [CM_OK, CM_CANCEL]);
        assert_eq!(commands(Buttons::YES_NO_CANCEL), [CM_YES, CM_NO, CM_CANCEL]);
    }

    #[test]
    fn a_huge_input_limit_does_not_overflow() {
        assert_eq!(field_right(10, usize::MAX, 60), 56);
        assert_eq!(field_right(i16::MAX, usize::MAX, 60), 56);
        assert_eq!(field_right(10, 5, 60), 16);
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
