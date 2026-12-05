// (C) 2026 - Enzo Lombardi

//! The calculator accessory, as Turbo Vision 2.0's demo had it.
//!
//! [`Calc`] is the arithmetic, the original `calcKey` state machine, with no
//! screen. [`run_calculator`] runs the dialog: twenty buttons and the display,
//! which takes the keys. The arrows move the window to fixed places, and Esc
//! closes it.
//!
//! The "←" button sends Esc's character, which the original's `calcKey` took
//! as Backspace and deletes the last digit, as Backspace on the keyboard
//! does. Esc on the keyboard still closes the dialog.
//!
//! The application this port comes from refused to open a second calculator
//! while one was showing. This port keeps no such guard: a modal dialog already blocks its caller, so
//! a program that wants the rule checks it before calling.

use std::num::FpCategory;

use turbo_vision::app::{Application, ModalTick};
use turbo_vision::core::command::{CM_USER, CommandId};
use turbo_vision::core::draw::DrawBuffer;
use turbo_vision::core::event::{
    Event, EventType, KB_BACKSPACE, KB_DOWN, KB_ENTER, KB_LEFT, KB_RIGHT, KB_UP,
};
use turbo_vision::core::geometry::Rect;
use turbo_vision::core::palette::Palette;
use turbo_vision::core::state::Options;
use turbo_vision::terminal::Terminal;
use turbo_vision::views::GroupLike;
use turbo_vision::views::button::Button;
use turbo_vision::views::dialog::Dialog;
use turbo_vision::views::view::{View, ViewCore, write_line_to_terminal};

use crate::i18n::tr;

/// The longest result shown before "Error" (`DISPLAYLEN`).
const DISPLAY_LEN: usize = 25;
/// The most digits that can be typed ("15 is max visible display length").
const MAX_DIGITS: usize = 15;

/// The button titles, row by row (`keyChar`). The second sends Esc's
/// character, which `Calc::key` takes as Backspace; the fourth is the
/// original's ± (CP437 0xF1).
const KEYS: [&str; 20] = [
    "C", "←", "%", "±", "7", "8", "9", "/", "4", "5", "6", "*", "1", "2", "3", "-", "0", ".", "=",
    "+",
];

/// What each button sends to [`Calc::key`], in the order of [`KEYS`].
const KEY_CHARS: [char; 20] = [
    'C', '\u{1b}', '%', '±', '7', '8', '9', '/', '4', '5', '6', '*', '1', '2', '3', '-', '0', '.',
    '=', '+',
];

/// The first of the buttons' commands (the original's single
/// `cmCalcButton` carried the button itself, which a command cannot).
const CM_CALC_KEY: CommandId = CM_USER + 120;

/// The calculator's state (`TCalcState`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Status {
    /// The next digit starts a new number (`csFirst`).
    First,
    /// A number is being typed (`csValid`).
    Valid,
    /// "Error" is shown; only C clears it (`csError`).
    Error,
}

/// The calculator's arithmetic, the original `TCalcDisplay` without the
/// screen.
#[derive(Debug, Clone, PartialEq)]
pub struct Calc {
    status: Status,
    number: String,
    negative: bool,
    operator: char,
    operand: f64,
}

impl Default for Calc {
    fn default() -> Self {
        Self::new()
    }
}

impl Calc {
    /// A cleared calculator showing `0`.
    #[must_use]
    pub fn new() -> Self {
        Self {
            status: Status::First,
            number: "0".to_owned(),
            negative: false,
            operator: '=',
            operand: 0.0,
        }
    }

    /// The display's text, such as `" 12.5"`, `"-3"` or `" Error"`.
    ///
    /// It is the sign (`-` or a blank) and the number.
    #[must_use]
    pub fn display(&self) -> String {
        let sign = if self.negative { '-' } else { ' ' };
        format!("{sign}{}", self.number)
    }

    /// Presses a key (`calcKey`).
    ///
    /// The keys are a digit, `.`, Backspace (`'\u{8}'`) or Esc's character
    /// (`'\u{1b}'`), `_` or `±` (change sign), `+ - * / = %`, Enter
    /// (`'\r'`) and `C` (clear). Other keys do nothing.
    pub fn key(&mut self, key: char) {
        let key = key.to_ascii_uppercase();
        if self.status == Status::Error && key != 'C' {
            return;
        }
        match key {
            '0'..='9' => {
                self.check_first();
                if self.number.len() < MAX_DIGITS {
                    if self.number == "0" {
                        self.number.clear();
                    }
                    self.number.push(key);
                }
            }
            '.' => {
                self.check_first();
                if !self.number.contains('.') {
                    self.number.push('.');
                }
            }
            '\u{8}' | '\u{1b}' => {
                self.check_first();
                if self.number.len() == 1 {
                    "0".clone_into(&mut self.number);
                } else {
                    self.number.pop();
                }
            }
            '_' | '±' => self.negative = !self.negative,
            '+' | '-' | '*' | '/' | '=' | '%' | '\r' => self.operate(key),
            'C' => *self = Self::new(),
            _ => {}
        }
    }

    /// An operator key: finishes the pending operation, then remembers
    /// this one and the number shown.
    fn operate(&mut self, key: char) {
        if self.status == Status::Valid {
            self.status = Status::First;
            let mut r = self.value();
            if key == '%' {
                if matches!(self.operator, '+' | '-') {
                    r = (self.operand * r) / 100.0;
                } else {
                    r /= 100.0;
                }
            }
            match self.operator {
                '+' => self.set_display(self.operand + r),
                '-' => self.set_display(self.operand - r),
                '*' => self.set_display(self.operand * r),
                '/' if r.classify() == FpCategory::Zero => self.error(),
                '/' => self.set_display(self.operand / r),
                _ => {}
            }
        }
        self.operator = key;
        self.operand = self.value();
    }

    /// The number shown, with its sign (`getDisplay`, `atof`: 0 for
    /// "Error").
    fn value(&self) -> f64 {
        let value = self.number.parse::<f64>().unwrap_or(0.0);
        if self.negative { -value } else { value }
    }

    /// Starts a new number if an operator was the last key (`checkFirst`).
    fn check_first(&mut self) {
        if self.status == Status::First {
            self.status = Status::Valid;
            "0".clone_into(&mut self.number);
            self.negative = false;
        }
    }

    /// Shows "Error" (`error`).
    fn error(&mut self) {
        self.status = Status::Error;
        self.number = tr!("tvx-classic-calculator-error");
        self.negative = false;
    }

    /// Shows a result (`setDisplay`): six decimals, trailing zeros and a
    /// trailing point dropped, "Error" when it is too long.
    fn set_display(&mut self, r: f64) {
        if !r.is_finite() {
            self.error();
            return;
        }
        self.negative = r < 0.0;
        let text = format!("{:.6}", r.abs());
        let text = text.trim_end_matches('0').trim_end_matches('.');
        // The original compared strlen - 1 with DISPLAYLEN.
        if text.len() > DISPLAY_LEN + 1 {
            self.error();
        } else {
            text.clone_into(&mut self.number);
        }
    }
}

/// The last `room` characters of `text`: a long result loses its first
/// characters, as the original's display did.
fn last_chars(text: &str, room: usize) -> String {
    let count = text.chars().count();
    text.chars().skip(count.saturating_sub(room)).collect()
}

/// The calculator's display (`TCalcDisplay`): it shows [`Calc::display`]
/// and takes the keys and the buttons' broadcasts.
#[derive(Debug)]
struct Display {
    core: ViewCore,
    calc: Calc,
    /// Where an arrow asked to move the window: `(x, y)` in desktop
    /// coordinates, either one `None` to keep it.
    moved: Option<(Option<i16>, Option<i16>)>,
}

impl Display {
    fn new(bounds: Rect) -> Self {
        let mut core = ViewCore::new(bounds);
        core.options |= Options::SELECTABLE;
        Self {
            core,
            calc: Calc::new(),
            moved: None,
        }
    }

    /// The key a keyboard event gives to [`Calc::key`], if any.
    fn key_char(event: &Event) -> Option<char> {
        match event.key_code {
            KB_BACKSPACE => Some('\u{8}'),
            KB_ENTER => Some('\r'),
            _ => event.typed_char(),
        }
    }
}

impl View for Display {
    fn core(&self) -> &ViewCore {
        &self.core
    }

    fn core_mut(&mut self) -> &mut ViewCore {
        &mut self.core
    }

    fn draw(&mut self, terminal: &mut Terminal) {
        let width = usize::try_from(self.core.bounds.width()).unwrap_or(0);
        let attr = self.map_color(1);
        let mut buf = DrawBuffer::new(width);
        buf.move_char(0, ' ', attr, width);
        // Right-aligned with one blank after; the original had no room for
        // longer results, here their first characters are cut.
        let room = width.saturating_sub(1);
        let text = last_chars(&self.calc.display(), room);
        let column = room.saturating_sub(text.chars().count());
        buf.move_str(column, &text, attr);
        write_line_to_terminal(terminal, 0, 0, &buf);
    }

    fn can_focus(&self) -> bool {
        true
    }

    fn handle_event(&mut self, event: &mut Event) {
        match event.what {
            EventType::Keyboard => {
                match event.key_code {
                    KB_UP => self.moved = Some((None, Some(3))),
                    KB_LEFT => self.moved = Some((Some(0), None)),
                    KB_RIGHT => self.moved = Some((Some(51), None)),
                    KB_DOWN => self.moved = Some((None, Some(8))),
                    _ => match Self::key_char(event) {
                        Some(key) => self.calc.key(key),
                        None => return,
                    },
                }
                event.clear();
            }
            EventType::Broadcast => {
                let index = event.command.checked_sub(CM_CALC_KEY).map(usize::from);
                if let Some(&key) = index.and_then(|index| KEY_CHARS.get(index)) {
                    self.calc.key(key);
                    event.clear();
                }
            }
            _ => {}
        }
    }

    fn get_palette(&self) -> Option<Palette> {
        // cpCalcPalette "\x13": the dialog's input line colour.
        Some(Palette::from_slice(&[0x13]))
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

/// Runs the calculator dialog until Esc or the close box.
///
/// The dialog sits at the right of the desktop, 24 columns by 15 rows.
pub fn run_calculator(app: &mut Application) {
    let origin = app.desktop.bounds().a;
    // TCalculator: TDialog(TRect(51, 3, 75, 18)).
    let bounds = Rect::new(origin.x + 51, origin.y + 3, origin.x + 75, origin.y + 18);
    let mut dialog = Dialog::new(bounds, &tr!("tvx-classic-calculator-title"));
    for (index, title) in (0_u16..).zip(KEYS) {
        let x = i16::try_from(index % 4).unwrap_or(0) * 5 + 2;
        let y = i16::try_from(index / 4).unwrap_or(0) * 2 + 4;
        // Controls are placed from the dialog's outer corner; inside the
        // frame that is one cell less each way.
        let mut button = Button::new(
            Rect::new(x - 1, y - 1, x + 4, y + 1),
            title,
            CM_CALC_KEY + index,
            false,
        );
        button.set_selectable(false);
        button.set_broadcast(true);
        dialog.add(button);
    }
    let display = dialog.add_typed(Display::new(Rect::new(2, 1, 20, 2)));
    dialog.prepare_modal(app);
    dialog.group_mut().focus_by_view_id(display.id());
    app.execute_modal(&mut dialog, |_, dialog| {
        let moved = dialog.get_mut(display).and_then(|d| d.moved.take());
        if let Some((x, y)) = moved {
            let bounds = dialog.bounds();
            let x = x.map_or(bounds.a.x, |x| x + origin.x);
            let y = y.map_or(bounds.a.y, |y| y + origin.y);
            dialog.set_bounds(Rect::new(x, y, x + bounds.width(), y + bounds.height()));
        }
        ModalTick::Continue
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pressed(keys: &str) -> String {
        let mut calc = Calc::new();
        for key in keys.chars() {
            calc.key(key);
        }
        calc.display()
    }

    #[test]
    fn starts_at_zero() {
        assert_eq!(Calc::new().display(), " 0");
    }

    #[test]
    fn adds_subtracts_multiplies_divides() {
        assert_eq!(pressed("12+30="), " 42");
        assert_eq!(pressed("5-8="), "-3");
        assert_eq!(pressed("2.5*4="), " 10");
        assert_eq!(pressed("1/4="), " 0.25");
        assert_eq!(pressed("1/3="), " 0.333333");
        assert_eq!(pressed("2/3="), " 0.666667");
    }

    #[test]
    fn small_sum_and_division_by_zero() {
        assert_eq!(pressed("12+3="), " 15");
        assert_eq!(pressed("1/0="), " Error");
    }

    #[test]
    fn a_negative_zero_result_shows_zero() {
        assert_eq!(pressed("0*5_="), " 0");
    }

    #[test]
    fn enter_works_like_equals() {
        assert_eq!(pressed("7*6\r"), " 42");
    }

    #[test]
    fn chains_operators_left_to_right() {
        assert_eq!(pressed("2+3*4="), " 20");
        assert_eq!(pressed("2+3*"), " 5");
    }

    #[test]
    fn percent_of_the_operand_after_plus_and_minus() {
        assert_eq!(pressed("200+10%"), " 220");
        assert_eq!(pressed("200-10%"), " 180");
        assert_eq!(pressed("200*10%"), " 20");
        assert_eq!(pressed("50/10%"), " 500");
    }

    #[test]
    fn percent_with_nothing_pending_leaves_the_number() {
        assert_eq!(pressed("50%"), " 50");
        assert_eq!(pressed("50%+1="), " 51");
    }

    #[test]
    fn division_by_zero_is_an_error_until_c() {
        assert_eq!(pressed("5/0="), " Error");
        assert_eq!(pressed("5/0=123+"), " Error");
        assert_eq!(pressed("5/0=c"), " 0");
        assert_eq!(pressed("5/0=C7+1="), " 8");
    }

    #[test]
    fn too_long_results_are_an_error() {
        // 1e30 has 31 digits.
        assert_eq!(pressed("999999999999999*999999999999999="), " Error");
        // 26 characters still fit.
        assert_eq!(pressed("999999999999999*12345="), " 12344999999999987712");
    }

    #[test]
    fn digits_stop_at_fifteen_but_the_point_does_not_count() {
        assert_eq!(pressed("1234567890123456789"), " 123456789012345");
        assert_eq!(pressed("12345678901234567.8"), " 123456789012345.");
        assert_eq!(pressed("1.2.3"), " 1.23");
    }

    #[test]
    fn leading_zero_is_replaced() {
        assert_eq!(pressed("007"), " 7");
        assert_eq!(pressed("0.5"), " 0.5");
        assert_eq!(pressed(".5"), " 0.5");
    }

    #[test]
    fn backspace_deletes_down_to_zero() {
        assert_eq!(pressed("123\u{8}"), " 12");
        assert_eq!(pressed("1\u{8}"), " 0");
        assert_eq!(pressed("1\u{8}\u{8}"), " 0");
    }

    #[test]
    fn sign_change_is_kept_and_counted() {
        assert_eq!(pressed("5_"), "-5");
        assert_eq!(pressed("5±±"), " 5");
        assert_eq!(pressed("5_+8="), " 3");
        // After an operator the new number starts positive.
        assert_eq!(pressed("5_+3="), "-2");
    }

    #[test]
    fn the_arrow_button_deletes_the_last_digit_and_other_keys_do_nothing() {
        assert_eq!(pressed("12\u{1b}x"), " 1");
        assert_eq!(pressed("1\u{1b}"), " 0");
    }

    #[test]
    fn a_trailing_point_still_reads_as_a_number() {
        assert_eq!(pressed("12.+1="), " 13");
    }

    #[test]
    fn a_long_result_keeps_its_last_digits_on_the_display() {
        let mut calc = Calc::new();
        calc.set_display(12_345_678_901_234_567_890.0);
        assert_eq!(calc.display(), " 12345678901234567168");
        // Seventeen cells fit: the first four characters are cut.
        assert_eq!(last_chars(&calc.display(), 17), "45678901234567168");
        assert_eq!(last_chars(" 42", 17), " 42");
    }

    #[test]
    fn negative_zero_shows_zero() {
        let mut calc = Calc::new();
        calc.set_display(-0.0);
        assert_eq!(calc.display(), " 0");
    }

    #[test]
    fn non_finite_results_are_an_error() {
        let mut calc = Calc::new();
        calc.set_display(f64::INFINITY);
        assert_eq!(calc.display(), " Error");
    }
}
