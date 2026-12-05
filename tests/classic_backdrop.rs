// (C) 2026 - Enzo Lombardi

//! The backdrop keeps the outer dialog on screen behind a nested box and is
//! gone afterwards, also when the nested run panics.

use std::cell::RefCell;
use std::io::Write as _;
use std::panic::{self, AssertUnwindSafe};
use std::rc::Rc;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::Duration;

use turbo_vision::app::Application;
use turbo_vision::core::command::CM_CANCEL;
use turbo_vision::core::event::{Event, KB_ESC};
use turbo_vision::core::geometry::Rect;
use turbo_vision::core::palette::Palette;
use turbo_vision::i18n;
use turbo_vision::terminal::Terminal;
use turbo_vision::test_util::test_terminal;
use turbo_vision::views::dialog::Dialog;
use turbo_vision::views::view::{View, ViewCore};
use tv_extensions::classic::backdrop::with_backdrop;
use tv_extensions::classic::msgbox::{Buttons, Kind, message_box};

type Frame = Vec<Vec<char>>;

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

/// An overlay that records every screen drawn.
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

fn has_outer(frame: &Frame) -> bool {
    frame[2].iter().collect::<String>().contains("Outer")
}

/// An application with an outer dialog drawn straight onto the terminal (so
/// it is on screen but not on the desktop, as a dialog in a modal run is) and
/// a recorder added after it.
fn setup() -> (Application, Rc<RefCell<Vec<Frame>>>) {
    i18n::set_locale("en");
    let mut app = Application::with_terminal(test_terminal(80, 25));
    let mut outer = Dialog::new(Rect::new(1, 2, 19, 8), "Outer");
    app.terminal.push_origin(outer.bounds().a);
    outer.draw(&mut app.terminal);
    app.terminal.pop_origin();
    let frames = Rc::new(RefCell::new(Vec::new()));
    app.add_overlay_widget(Recorder {
        core: ViewCore::new(Rect::new(0, 0, 1, 1)),
        frames: Rc::clone(&frames),
    });
    (app, frames)
}

#[test]
fn the_outer_dialog_stays_behind_the_box_and_goes_afterwards() {
    let _watchdog = watchdog();
    let (mut app, frames) = setup();
    app.terminal
        .event_injector()
        .send(Event::keyboard(KB_ESC))
        .unwrap();

    let answer = with_backdrop(&mut app, |app| {
        message_box(app, "Saved", Kind::Information, Buttons::OK)
    });

    assert_eq!(answer, CM_CANCEL);
    {
        let frames = frames.borrow();
        let inside = frames
            .iter()
            .find(|frame| {
                frame
                    .iter()
                    .any(|row| row.iter().collect::<String>().contains(" Information "))
            })
            .expect("a frame with the box open");
        assert!(has_outer(inside), "the outer dialog shows behind the box");
    }
    let seen = frames.borrow().len();
    app.draw();
    let frames = frames.borrow();
    assert!(frames.len() > seen, "the screen redrew after the box");
    assert!(!has_outer(frames.last().unwrap()), "the backdrop is gone");
}

#[test]
fn the_backdrop_is_removed_when_the_run_panics() {
    let (mut app, frames) = setup();

    let outcome = panic::catch_unwind(AssertUnwindSafe(|| {
        with_backdrop(&mut app, |_| panic!("boom"))
    }));

    assert!(outcome.is_err(), "the panic goes on");
    app.draw();
    assert!(!has_outer(frames.borrow().last().unwrap()));
}

#[test]
fn the_result_of_the_run_comes_back() {
    let (mut app, _frames) = setup();

    assert_eq!(with_backdrop(&mut app, |_| 7), 7);
}
