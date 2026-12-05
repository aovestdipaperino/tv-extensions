// (C) 2026 - Enzo Lombardi

//! The classic message box: Enter answers, and the box is 40 by 9 in the
//! middle of the desktop under its title.

use std::cell::RefCell;
use std::io::Write as _;
use std::rc::Rc;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::Duration;

use turbo_vision::app::Application;
use turbo_vision::core::command::CM_OK;
use turbo_vision::core::event::{Event, KB_ENTER, KB_ESC, parse_key_chord};
use turbo_vision::core::geometry::Rect;
use turbo_vision::core::palette::Palette;
use turbo_vision::i18n;
use turbo_vision::terminal::Terminal;
use turbo_vision::test_util::test_terminal;
use turbo_vision::views::view::{View, ViewCore};
use tv_extensions::classic::msgbox::{Buttons, Kind, input_box, message_box};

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

fn row(frame: &Frame, y: i16, from: i16, to: i16) -> String {
    (from..to)
        .map(|x| frame[usize::try_from(y).unwrap()][usize::try_from(x).unwrap()])
        .collect()
}

#[test]
fn enter_answers_ok_in_a_box_centred_on_the_desktop() {
    let _watchdog = watchdog();
    i18n::set_locale("en");
    let mut app = Application::with_terminal(test_terminal(80, 25));
    let frames = Rc::new(RefCell::new(Vec::new()));
    app.add_overlay_widget(Recorder {
        core: ViewCore::new(Rect::new(0, 0, 1, 1)),
        frames: Rc::clone(&frames),
    });
    let desktop = app.desktop.bounds();
    let left = desktop.a.x + (desktop.width() - 40) / 2;
    let top = desktop.a.y + (desktop.height() - 9) / 2;
    app.terminal
        .event_injector()
        .send(Event::keyboard(KB_ENTER))
        .unwrap();

    let answer = message_box(&mut app, "Saved", Kind::Information, Buttons::OK);

    assert_eq!(answer, CM_OK);
    let frames = frames.borrow();
    let frame = frames
        .iter()
        .find(|frame| row(frame, top, left, left + 40).contains(" Information "))
        .expect("a frame with the box and its title");
    let corner = |x, y| frame[usize::try_from(y).unwrap()][usize::try_from(x).unwrap()];
    assert_eq!(corner(left, top), '╔');
    assert_eq!(corner(left + 39, top), '╗');
    assert_eq!(corner(left, top + 8), '╚');
    assert_eq!(corner(left + 39, top + 8), '╝');
    assert!(row(frame, top + 2, left, left + 40).contains("Saved"));
}

#[test]
fn the_input_box_starts_in_its_field_and_enter_returns_the_text() {
    let _watchdog = watchdog();
    i18n::set_locale("en");
    let mut app = Application::with_terminal(test_terminal(80, 25));
    let keys = app.terminal.event_injector();
    for chord in ["h", "i"] {
        keys.send(parse_key_chord(chord).unwrap()).unwrap();
    }
    keys.send(Event::keyboard(KB_ENTER)).unwrap();

    let answer = input_box(&mut app, "Name", "~N~ame", "", 20);

    assert_eq!(answer.as_deref(), Some("hi"));
}

#[test]
fn escape_leaves_the_input_box_without_a_text() {
    let _watchdog = watchdog();
    i18n::set_locale("en");
    let mut app = Application::with_terminal(test_terminal(80, 25));
    app.terminal
        .event_injector()
        .send(Event::keyboard(KB_ESC))
        .unwrap();

    assert_eq!(input_box(&mut app, "Name", "~N~ame", "abc", 20), None);
}
