// (C) 2026 - Enzo Lombardi

//! The calendar dialog on the test terminal: its title, the month heading
//! after a key, and the day chosen.

use std::cell::RefCell;
use std::io::Write as _;
use std::rc::Rc;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::Duration;

use chrono::NaiveDate;
use turbo_vision::app::Application;
use turbo_vision::core::event::{Event, KB_ENTER, KB_ESC, KB_PGDN};
use turbo_vision::core::geometry::Rect;
use turbo_vision::core::palette::Palette;
use turbo_vision::i18n;
use turbo_vision::terminal::Terminal;
use turbo_vision::test_util::test_terminal;
use turbo_vision::views::view::{View, ViewCore};
use tv_extensions::classic::calendar::run_calendar;

type Frame = Vec<String>;

/// Ends the test binary if a test hangs in a modal loop.
struct Watchdog {
    _disarm: Sender<()>,
}

fn watchdog() -> Watchdog {
    let test = std::thread::current().name().unwrap_or("<test>").to_owned();
    let (disarm, armed) = mpsc::channel::<()>();
    std::thread::spawn(move || {
        if armed.recv_timeout(Duration::from_secs(20)) == Err(RecvTimeoutError::Timeout) {
            let _ = writeln!(std::io::stderr(), "test `{test}` hung in a modal loop");
            std::process::exit(101);
        }
    });
    Watchdog { _disarm: disarm }
}

/// An overlay that records every screen drawn, one string per row.
struct Recorder {
    core: ViewCore,
    frames: Rc<RefCell<Vec<Frame>>>,
}

impl View for Recorder {
    fn core(&self) -> &ViewCore {
        &self.core
    }

    fn core_mut(&mut self) -> &mut ViewCore {
        &mut self.core
    }

    fn draw(&mut self, terminal: &mut Terminal) {
        let frame = (0..25)
            .map(|y| {
                (0..80)
                    .map(|x| terminal.read_cell(x, y).map_or(' ', |cell| cell.ch))
                    .collect()
            })
            .collect();
        self.frames.borrow_mut().push(frame);
    }

    fn handle_event(&mut self, _event: &mut Event) {}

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

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

/// Runs the calendar for `today` with `keys` queued, returning the answer
/// and every screen drawn.
fn run(today: NaiveDate, keys: &[u16]) -> (Option<NaiveDate>, Vec<Frame>) {
    i18n::set_locale("en");
    let mut app = Application::with_terminal(test_terminal(80, 25));
    let frames = Rc::new(RefCell::new(Vec::new()));
    app.add_overlay_widget(Recorder {
        core: ViewCore::new(Rect::new(0, 0, 1, 1)),
        frames: Rc::clone(&frames),
    });
    let injector = app.terminal.event_injector();
    for key in keys {
        injector.send(Event::keyboard(*key)).unwrap();
    }
    let chosen = run_calendar(&mut app, today);
    let frames = frames.borrow().clone();
    (chosen, frames)
}

fn shows(frames: &[Frame], text: &str) -> bool {
    frames
        .iter()
        .any(|frame| frame.iter().any(|row| row.contains(text)))
}

#[test]
fn the_calendar_titles_itself_and_follows_the_month_keys() {
    let _watchdog = watchdog();
    let (chosen, frames) = run(date(1996, 12, 5), &[KB_PGDN, KB_ESC]);
    assert_eq!(chosen, None);
    assert!(shows(&frames, " Calendar "));
    assert!(shows(&frames, "December 1996"));
    assert!(shows(&frames, "January 1997"));
    assert!(shows(&frames, "Su Mo Tu We Th Fr Sa"));
}

#[test]
fn enter_returns_the_day_after_today() {
    let _watchdog = watchdog();
    let (chosen, _) = run(date(1996, 12, 5), &[KB_ENTER]);
    assert_eq!(chosen, Some(date(1996, 12, 6)));
}

#[test]
fn enter_past_the_month_end_returns_nothing() {
    let _watchdog = watchdog();
    // Today is the last day, so the selection starts on the 32nd; Enter
    // does not end the dialog and Esc does.
    let (chosen, _) = run(date(1996, 12, 31), &[KB_ENTER, KB_ESC]);
    assert_eq!(chosen, None);
}
