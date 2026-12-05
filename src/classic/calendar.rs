// (C) 2026 - Enzo Lombardi

//! The calendar accessory of Turbo Vision 2.0's demo, modified to select the
//! day after today.
//!
//! [`Month`] is the month shown and the selected day, with no screen.
//! [`run_calendar`] runs the dialog: `+` or `PgDn` and the ▲ show the next
//! month, `-` or `PgUp` and the ▼ the previous one, the arrows move the
//! selected day within the month, and Enter or a double click chooses the
//! selected day. Esc or the close box chooses nothing.
//!
//! As in the modified calendar, the selection starts on the day after today,
//! today is shown in its own colour, and the selection keeps its day number
//! when the month changes. A selected day past the end of the month chooses
//! nothing.
//!
//! Month lengths come from `chrono`, so leap years follow the Gregorian
//! rule. The original treated every fourth year as a leap year, which
//! differs for 1900 and 2100.
//!
//! The original opened over a still copy of the screen when called from a
//! dialog; wrap the call in [`with_backdrop`](super::backdrop::with_backdrop)
//! for that.

use chrono::{Datelike, NaiveDate};
use turbo_vision::app::{Application, ModalTick};
use turbo_vision::core::command::CM_OK;
use turbo_vision::core::draw::DrawBuffer;
use turbo_vision::core::event::{
    Event, EventType, KB_DOWN, KB_ENTER, KB_LEFT, KB_PGDN, KB_PGUP, KB_RIGHT, KB_UP,
};
use turbo_vision::core::geometry::Rect;
use turbo_vision::core::palette::{Attr, Palette};
use turbo_vision::core::state::Options;
use turbo_vision::terminal::Terminal;
use turbo_vision::views::dialog::Dialog;
use turbo_vision::views::view::{View, ViewCore, write_line_to_terminal};
use turbo_vision::views::{GroupLike, Handle};

use crate::i18n::tr;

/// The ids of the month names, January first.
const MONTH_IDS: [&str; 12] = [
    "tvx-classic-calendar-month-1",
    "tvx-classic-calendar-month-2",
    "tvx-classic-calendar-month-3",
    "tvx-classic-calendar-month-4",
    "tvx-classic-calendar-month-5",
    "tvx-classic-calendar-month-6",
    "tvx-classic-calendar-month-7",
    "tvx-classic-calendar-month-8",
    "tvx-classic-calendar-month-9",
    "tvx-classic-calendar-month-10",
    "tvx-classic-calendar-month-11",
    "tvx-classic-calendar-month-12",
];

/// The ids of the weekday headings, Sunday first.
const WEEKDAY_IDS: [&str; 7] = [
    "tvx-classic-calendar-day-su",
    "tvx-classic-calendar-day-mo",
    "tvx-classic-calendar-day-tu",
    "tvx-classic-calendar-day-we",
    "tvx-classic-calendar-day-th",
    "tvx-classic-calendar-day-fr",
    "tvx-classic-calendar-day-sa",
];

/// The view's width: seven columns of three.
const WIDTH: usize = 20;

/// The column of ▲ (next month) and of ▼ (previous month) on the title.
const NEXT_COLUMN: i16 = 15;
const PREVIOUS_COLUMN: i16 = 18;

/// The day of the week of a date, 0 for Sunday (the original `dayOfWeek`).
fn day_of_week(day: i32, month: i32, year: i32) -> i32 {
    let (month, year) = if month < 3 {
        (month + 10, year - 1)
    } else {
        (month - 2, year)
    };
    let century = year / 100;
    let yr = year % 100;
    let dw = ((26 * month - 2) / 10 + day + yr + yr / 4 + century / 4 - 2 * century) % 7;
    if dw < 0 { dw + 7 } else { dw }
}

/// What a key or a click asks of the dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Nothing more than a redraw.
    None,
    /// End the dialog with this day.
    Choose(NaiveDate),
}

/// The month shown, the selected day and today (`TCalendarView`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Month {
    /// The year shown.
    pub year: i32,
    /// The month shown, 1 to 12.
    pub month: i32,
    /// The selected day number; it may be past the month's end.
    pub selected: i32,
    today: NaiveDate,
}

impl Month {
    /// Today's month, the day after today selected (`selDay++`).
    #[must_use]
    pub fn new(today: NaiveDate) -> Self {
        Self {
            year: today.year(),
            month: i32::try_from(today.month()).unwrap_or(1),
            selected: i32::try_from(today.day()).unwrap_or(1) + 1,
            today,
        }
    }

    /// The days of the month shown, by the Gregorian calendar.
    #[must_use]
    pub fn days(&self) -> i32 {
        let first = u32::try_from(self.month)
            .ok()
            .and_then(|month| NaiveDate::from_ymd_opt(self.year, month, 1));
        first
            .and_then(|first| first.checked_add_months(chrono::Months::new(1)))
            .zip(first)
            .map_or(31, |(next, first)| {
                i32::try_from(next.signed_duration_since(first).num_days()).unwrap_or(31)
            })
    }

    /// Shows the next month.
    pub fn next(&mut self) {
        self.month += 1;
        if self.month > 12 {
            self.year += 1;
            self.month = 1;
        }
    }

    /// Shows the previous month.
    pub fn previous(&mut self) {
        self.month -= 1;
        if self.month < 1 {
            self.year -= 1;
            self.month = 12;
        }
    }

    /// The selected day as a date, `None` past the month's end.
    #[must_use]
    pub fn selected_date(&self) -> Option<NaiveDate> {
        NaiveDate::from_ymd_opt(
            self.year,
            u32::try_from(self.month).ok()?,
            u32::try_from(self.selected).ok()?,
        )
    }

    /// The day number shown in the first column of week `row` (0 to 5);
    /// below 1 or past the end, the cell is blank.
    fn first_of_row(&self, row: i32) -> i32 {
        1 - day_of_week(1, self.month, self.year) + row * 7
    }

    /// The title: month, year, ▲ and ▼.
    #[must_use]
    pub fn title(&self) -> String {
        let index = usize::try_from(self.month - 1).unwrap_or(0);
        let name = MONTH_IDS.get(index).map_or_else(String::new, |id| tr!(*id));
        format!("{name:>9} {:>4} ▲  ▼ ", self.year)
    }

    /// The text of week `row` (0 to 5), two characters a day.
    #[must_use]
    pub fn week(&self, row: i32) -> String {
        (0..7)
            .map(|column| {
                let day = self.first_of_row(row) + column;
                if (1..=self.days()).contains(&day) {
                    format!("{day:>2} ")
                } else {
                    "   ".to_owned()
                }
            })
            .collect::<String>()
            .chars()
            .take(WIDTH)
            .collect()
    }

    /// Whether `day` of the month shown is today.
    fn is_today(&self, day: i32) -> bool {
        self.year == self.today.year()
            && i32::try_from(self.today.month()).is_ok_and(|m| m == self.month)
            && i32::try_from(self.today.day()).is_ok_and(|d| d == day)
    }

    /// Answers a key (the original `handleEvent`).
    ///
    /// It returns `None` for keys the calendar leaves to the dialog.
    pub fn key(&mut self, key_code: u16, ch: Option<char>) -> Option<Action> {
        let days = self.days();
        match (key_code, ch) {
            (_, Some('+')) | (KB_PGDN, _) => self.next(),
            (_, Some('-')) | (KB_PGUP, _) => self.previous(),
            (KB_ENTER, _) => return Some(self.choose()),
            (KB_DOWN, _) => {
                self.selected += 7;
                if self.selected > days {
                    self.selected -= 7;
                }
            }
            (KB_UP, _) => {
                self.selected -= 7;
                if self.selected < 1 {
                    self.selected += 7;
                }
            }
            (KB_RIGHT, _) => {
                self.selected += 1;
                if self.selected > days {
                    self.selected -= 1;
                }
            }
            (KB_LEFT, _) => {
                self.selected -= 1;
                if self.selected < 1 {
                    self.selected += 1;
                }
            }
            _ => return None,
        }
        Some(Action::None)
    }

    /// Answers a click at `(x, y)` inside the view; a double click on a day
    /// also chooses it, but not one on an arrow, the headings or a blank.
    pub fn click(&mut self, x: i16, y: i16, double: bool) -> Action {
        if y == 0 && x == NEXT_COLUMN {
            self.next();
        } else if y == 0 && x == PREVIOUS_COLUMN {
            self.previous();
        }
        let day =
            i32::from(x / 3) + i32::from(y - 2) * 7 + 1 - day_of_week(1, self.month, self.year);
        let on_a_day = y >= 2 && day > 0 && day <= self.days() && x % 3 != 2;
        if on_a_day {
            self.selected = day;
        }
        if double && on_a_day {
            self.choose()
        } else {
            Action::None
        }
    }

    /// Chooses the selected day, if it is a real date.
    fn choose(&self) -> Action {
        self.selected_date().map_or(Action::None, Action::Choose)
    }
}

/// The calendar's view (`TCalendarView`).
#[derive(Debug)]
struct CalendarView {
    core: ViewCore,
    month: Month,
    /// The day chosen, not yet taken by the dialog's loop.
    chosen: Option<NaiveDate>,
}

impl CalendarView {
    fn new(bounds: Rect, today: NaiveDate) -> Self {
        let mut core = ViewCore::new(bounds);
        core.options |= Options::SELECTABLE;
        Self {
            core,
            month: Month::new(today),
            chosen: None,
        }
    }

    fn act(&mut self, action: Action) {
        if let Action::Choose(day) = action {
            self.chosen = Some(day);
        }
    }
}

impl View for CalendarView {
    fn core(&self) -> &ViewCore {
        &self.core
    }

    fn core_mut(&mut self) -> &mut ViewCore {
        &mut self.core
    }

    fn draw(&mut self, terminal: &mut Terminal) {
        // getColor(6), (8) and (9) of the gray dialog, and the inverse of
        // the first for the selected day.
        let color = self.map_color(6);
        let sunday = self.map_color(8);
        let bold = self.map_color(9);
        let inverse = Attr::from_u8(color.to_u8().rotate_left(4) & 0x7F);
        let month = &self.month;
        let mut line = |y: i16, fill: &dyn Fn(&mut DrawBuffer)| {
            let mut buf = DrawBuffer::new(WIDTH);
            buf.move_char(0, ' ', color, WIDTH);
            fill(&mut buf);
            write_line_to_terminal(terminal, 0, y, &buf);
        };
        line(0, &|buf| buf.move_str(0, &month.title(), color));
        line(1, &|buf| {
            for (column, id) in (0_usize..).zip(WEEKDAY_IDS) {
                let attr = if column == 0 { sunday } else { color };
                buf.move_str(column * 3, &tr!(id), attr);
            }
        });
        for row in 0..6_i16 {
            line(row + 2, &|buf| {
                for column in 0..7_i16 {
                    let day = month.first_of_row(i32::from(row)) + i32::from(column);
                    if !(1..=month.days()).contains(&day) {
                        continue;
                    }
                    let attr = if day == month.selected {
                        inverse
                    } else if month.is_today(day) {
                        bold
                    } else if column == 0 {
                        sunday
                    } else {
                        color
                    };
                    let at = usize::try_from(column * 3).unwrap_or(0);
                    buf.move_str(at, &format!("{day:>2}"), attr);
                }
            });
        }
    }

    fn can_focus(&self) -> bool {
        true
    }

    fn handle_event(&mut self, event: &mut Event) {
        match event.what {
            EventType::Keyboard => {
                if let Some(action) = self.month.key(event.key_code, event.typed_char()) {
                    self.act(action);
                    event.clear();
                }
            }
            EventType::MouseDown => {
                // The position is already the view's own.
                let at = event.mouse.pos;
                let action = self.month.click(at.x, at.y, event.mouse.double_click);
                self.act(action);
                event.clear();
            }
            _ => {}
        }
    }

    fn get_palette(&self) -> Option<Palette> {
        None
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

/// Runs the calendar dialog, opened on the month of `today`.
///
/// Returns the day chosen with Enter or a double click, or `None` if the
/// dialog was closed with Esc or the close box. `today` is shown in its own
/// colour and the day after it is selected first.
pub fn run_calendar(app: &mut Application, today: NaiveDate) -> Option<NaiveDate> {
    let origin = app.desktop.bounds().a;
    // TCalendarWindow: TDialog(TRect(1, 1, 23, 11)), the view inside the
    // frame, one cell less each way than the original's outer corner.
    let bounds = Rect::new(origin.x + 1, origin.y + 1, origin.x + 23, origin.y + 11);
    let mut dialog = Dialog::new(bounds, &tr!("tvx-classic-calendar-title"));
    let view: Handle<CalendarView> =
        dialog.add_typed(CalendarView::new(Rect::new(0, 0, 20, 8), today));
    dialog.prepare_modal(app);
    dialog.group_mut().focus_by_view_id(view.id());
    let mut chosen = None;
    app.execute_modal(&mut dialog, |_, dialog| {
        chosen = dialog.get_mut(view).and_then(|v| v.chosen.take());
        if chosen.is_some() {
            ModalTick::End(CM_OK)
        } else {
            ModalTick::Continue
        }
    });
    chosen
}

#[cfg(test)]
mod tests {
    use chrono::Weekday;

    use super::*;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn day_of_week_agrees_with_chrono() {
        let mut day = date(1990, 1, 1);
        while day < date(2040, 1, 1) {
            let expected = i32::try_from(day.weekday().num_days_from_sunday()).unwrap();
            let got = day_of_week(
                i32::try_from(day.day()).unwrap(),
                i32::try_from(day.month()).unwrap(),
                day.year(),
            );
            assert_eq!(got, expected, "{day}");
            day = day.succ_opt().unwrap();
        }
        assert_eq!(date(1996, 12, 1).weekday(), Weekday::Sun);
    }

    #[test]
    fn selection_starts_after_today() {
        let month = Month::new(date(1996, 12, 5));
        assert_eq!((month.year, month.month, month.selected), (1996, 12, 6));
    }

    #[test]
    fn title_and_weeks() {
        let month = Month::new(date(1996, 12, 5));
        assert_eq!(month.title(), " December 1996 ▲  ▼ ");
        // 1 December 1996 was a Sunday.
        assert_eq!(month.week(0), " 1  2  3  4  5  6  7");
        assert_eq!(month.week(4), format!("29 30 31{}", " ".repeat(12)));
        assert_eq!(month.week(5), " ".repeat(20));
        let february = Month::new(date(1997, 2, 10));
        assert_eq!(february.week(0), format!("{} 1", " ".repeat(18)));
    }

    #[test]
    fn leap_years_follow_the_gregorian_rule() {
        assert_eq!(Month::new(date(1996, 2, 1)).days(), 29);
        assert_eq!(Month::new(date(2000, 2, 1)).days(), 29);
        assert_eq!(Month::new(date(1900, 2, 1)).days(), 28);
        assert_eq!(Month::new(date(1997, 2, 1)).days(), 28);
        assert_eq!(Month::new(date(1997, 4, 1)).days(), 30);
        assert_eq!(Month::new(date(1997, 12, 1)).days(), 31);
    }

    #[test]
    fn months_wrap_around_the_year() {
        let mut month = Month::new(date(1996, 12, 5));
        assert_eq!(month.key(0, Some('+')), Some(Action::None));
        assert_eq!((month.year, month.month), (1997, 1));
        month.key(KB_PGUP, None);
        month.key(KB_PGUP, None);
        assert_eq!((month.year, month.month), (1996, 11));
        month.key(KB_PGDN, None);
        month.key(0, Some('-'));
        assert_eq!((month.year, month.month), (1996, 11));
    }

    #[test]
    fn arrows_stay_within_the_month() {
        let mut month = Month::new(date(1996, 12, 1));
        assert_eq!(month.selected, 2);
        month.key(KB_UP, None);
        assert_eq!(month.selected, 2);
        month.key(KB_DOWN, None);
        assert_eq!(month.selected, 9);
        month.key(KB_LEFT, None);
        month.key(KB_LEFT, None);
        month.key(KB_LEFT, None);
        assert_eq!(month.selected, 6);
        for _ in 0..40 {
            month.key(KB_RIGHT, None);
        }
        assert_eq!(month.selected, 31);
        month.key(KB_DOWN, None);
        assert_eq!(month.selected, 31);
    }

    #[test]
    fn enter_chooses_the_selected_day() {
        let mut month = Month::new(date(1996, 12, 5));
        assert_eq!(
            month.key(KB_ENTER, None),
            Some(Action::Choose(date(1996, 12, 6)))
        );
        assert_eq!(month.key(0x1b, None), None);
    }

    #[test]
    fn a_day_past_the_end_chooses_nothing() {
        // Today is the last day: the selection starts on the 32nd.
        let mut month = Month::new(date(1996, 12, 31));
        assert_eq!(month.selected, 32);
        assert_eq!(month.key(KB_ENTER, None), Some(Action::None));
        // The 31st selected, then February.
        let mut month = Month::new(date(1997, 1, 30));
        month.key(0, Some('+'));
        assert_eq!(month.selected, 31);
        assert_eq!(month.key(KB_ENTER, None), Some(Action::None));
    }

    #[test]
    fn clicks_select_days_and_change_months() {
        let mut month = Month::new(date(1996, 12, 5));
        // Row 2 is the first week; column 3 is Monday 2 December.
        assert_eq!(month.click(3, 2, false), Action::None);
        assert_eq!(month.selected, 2);
        // The blank between two days selects nothing.
        month.click(5, 3, false);
        assert_eq!(month.selected, 2);
        assert_eq!(month.click(4, 3, true), Action::Choose(date(1996, 12, 9)));
        month.click(NEXT_COLUMN, 0, false);
        assert_eq!((month.year, month.month), (1997, 1));
        month.click(PREVIOUS_COLUMN, 0, false);
        month.click(PREVIOUS_COLUMN, 0, false);
        assert_eq!((month.year, month.month), (1996, 11));
    }

    #[test]
    fn a_double_click_chooses_only_on_a_day() {
        let mut month = Month::new(date(1996, 12, 5));
        assert_eq!(month.click(NEXT_COLUMN, 0, true), Action::None);
        assert_eq!((month.year, month.month), (1997, 1));
        assert_eq!(month.click(PREVIOUS_COLUMN, 0, true), Action::None);
        assert_eq!(month.click(3, 1, true), Action::None);
        assert_eq!(month.click(2, 2, true), Action::None);
        assert_eq!(month.click(5, 3, true), Action::None);
        assert_eq!(month.click(4, 3, true), Action::Choose(date(1996, 12, 9)));
    }
}
