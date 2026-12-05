// (C) 2026 - Enzo Lombardi

//! The calculator dialog on the test terminal: its title, and the display
//! after typed keys.

use std::cell::RefCell;
use std::io::Write as _;
use std::rc::Rc;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::Duration;

use turbo_vision::app::Application;
use turbo_vision::core::event::{Event, KB_ESC};
use turbo_vision::core::geometry::Rect;
use turbo_vision::core::palette::Palette;
use turbo_vision::i18n;
use turbo_vision::terminal::Terminal;
use turbo_vision::test_util::test_terminal;
use turbo_vision::views::view::{View, ViewCore};
use tv_extensions::classic::calculator::run_calculator;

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

#[test]
fn the_calculator_titles_itself_and_shows_the_sum() {
    let _watchdog = watchdog();
    i18n::set_locale("en");
    let mut app = Application::with_terminal(test_terminal(80, 25));
    let frames = Rc::new(RefCell::new(Vec::new()));
    app.add_overlay_widget(Recorder {
        core: ViewCore::new(Rect::new(0, 0, 1, 1)),
        frames: Rc::clone(&frames),
    });
    let origin = app.desktop.bounds().a;
    let keys = app.terminal.event_injector();
    for c in "12+30=".chars() {
        keys.send(Event::keyboard(u16::try_from(u32::from(c)).unwrap()))
            .unwrap();
    }
    keys.send(Event::keyboard(KB_ESC)).unwrap();

    run_calculator(&mut app);

    let frames = frames.borrow();
    // The dialog is at (51, 3) on the desktop; the display at (3, 2) in it.
    let title_row = usize::try_from(origin.y + 3).unwrap();
    let display_row = usize::try_from(origin.y + 3 + 2).unwrap();
    let frame = frames
        .iter()
        .rev()
        .find(|frame| frame[title_row].contains(" Calculator "))
        .expect("a frame showing the calculator");
    let display: String = frame[display_row]
        .chars()
        .skip(usize::try_from(origin.x + 51 + 3).unwrap())
        .take(18)
        .collect();
    assert_eq!(display.trim(), "42");
}
