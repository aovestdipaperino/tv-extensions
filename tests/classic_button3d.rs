// (C) 2026 - Enzo Lombardi

//! The classic raised button: its three rows, colours, focus box and keys.

use std::cell::RefCell;
use std::io::Write as _;
use std::rc::Rc;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::Duration;

use turbo_vision::app::Application;
use turbo_vision::core::command::{CM_CANCEL, CommandId};
use turbo_vision::core::draw::Cell;
use turbo_vision::core::event::{
    Event, EventType, KB_ENTER, KB_ESC, MB_LEFT_BUTTON, parse_key_chord,
};
use turbo_vision::core::geometry::{Point, Rect};
use turbo_vision::core::palette::{Attr, Palette};
use turbo_vision::terminal::Terminal;
use turbo_vision::test_util::test_terminal;
use turbo_vision::views::GroupLike;
use turbo_vision::views::button::set_press_animation;
use turbo_vision::views::dialog::Dialog;
use turbo_vision::views::input_line::InputLine;
use turbo_vision::views::view::{View, ViewCore};
use tv_extensions::classic::button3d::Button3D;

/// Light grey: white text (the light edges and a highlighted label).
const WHITE: u8 = 0x7F;
/// Light grey: black text (the dark edges and a plain label).
const BLACK: u8 = 0x70;
/// Light grey: yellow text (a plain label's shortcut).
const YELLOW: u8 = 0x7E;

const CM_BACK: CommandId = 200;
const CM_NEXT: CommandId = 201;

type Frame = Vec<Vec<Cell>>;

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

/// An overlay that records every screen drawn, cell by cell.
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
                    .map(|x| {
                        terminal
                            .read_cell(x, y)
                            .unwrap_or(Cell::new(' ', Attr::from_u8(0)))
                    })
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

fn key(chord: &str) -> Event {
    parse_key_chord(chord).unwrap()
}

fn text(frame: &Frame, row: i16, from: i16, to: i16) -> String {
    (from..to)
        .map(|x| frame[usize::try_from(row).unwrap()][usize::try_from(x).unwrap()].ch)
        .collect()
}

fn attr(frame: &Frame, x: i16, y: i16) -> u8 {
    frame[usize::try_from(y).unwrap()][usize::try_from(x).unwrap()]
        .attr
        .to_u8()
}

/// Runs a dialog of two buttons, "< ~B~ack" and the default "~N~ext >",
/// with `events` queued, recording every screen drawn.
fn run(events: Vec<Event>) -> (CommandId, Vec<Frame>) {
    let _watchdog = watchdog();
    set_press_animation(Duration::ZERO);
    let mut app = Application::with_terminal(test_terminal(80, 25));
    let frames = Rc::new(RefCell::new(Vec::new()));
    app.add_overlay_widget(Recorder {
        core: ViewCore::new(Rect::new(0, 0, 1, 1)),
        frames: Rc::clone(&frames),
    });
    let keys = app.terminal.event_injector();
    for event in events {
        keys.send(event).unwrap();
    }
    let mut dialog = Dialog::new(Rect::new(20, 2, 60, 14), "Test");
    dialog.add(InputLine::new(Rect::new(4, 2, 30, 3), 40));
    dialog.add(Button3D::new(
        Rect::new(4, 7, 16, 10),
        "< ~B~ack",
        CM_BACK,
        false,
    ));
    dialog.add(Button3D::new(
        Rect::new(17, 7, 29, 10),
        "~N~ext >",
        CM_NEXT,
        true,
    ));
    let result = dialog.execute(&mut app);
    let frames = frames.borrow().clone();
    (result, frames)
}

/// Dialog at (20, 2), button at (4, 7) inside its frame: column 25; the row
/// is found by searching, as it depends on the desktop's first row.
const BACK_X: i16 = 25;
const NEXT_X: i16 = 38;

/// The first frame with the buttons drawn, and the buttons' top row.
fn first_with_buttons(frames: &[Frame]) -> (&Frame, i16) {
    for frame in frames {
        for y in 0..23 {
            if text(frame, y + 1, BACK_X, BACK_X + 12).contains("Back") {
                return (frame, y);
            }
        }
    }
    panic!("a frame with the buttons");
}

#[test]
fn a_button_is_a_raised_box_with_its_label_in_the_middle() {
    let (_, frames) = run(vec![Event::keyboard(KB_ESC)]);
    let (frame, top) = first_with_buttons(&frames);

    assert_eq!(text(frame, top, BACK_X, BACK_X + 12), "┌──────────┐");
    assert_eq!(text(frame, top + 1, BACK_X, BACK_X + 12), "│  < Back  │");
    assert_eq!(text(frame, top + 2, BACK_X, BACK_X + 12), "└──────────┘");
    assert_eq!(text(frame, top, NEXT_X, NEXT_X + 12), "┌──────────┐");
    assert_eq!(text(frame, top + 1, NEXT_X, NEXT_X + 12), "│  Next >  │");
    assert_eq!(text(frame, top + 2, NEXT_X, NEXT_X + 12), "└──────────┘");
    // No shadow beside: the column between the buttons stays blank.
    for y in top..top + 3 {
        assert_eq!(text(frame, y, BACK_X + 12, NEXT_X), " ");
    }

    // Light top and left edges, dark bottom and right ones.
    let right = BACK_X + 11;
    assert_eq!(attr(frame, BACK_X, top), WHITE);
    assert_eq!(attr(frame, BACK_X + 5, top), WHITE);
    assert_eq!(attr(frame, right, top), BLACK);
    assert_eq!(attr(frame, BACK_X, top + 1), WHITE);
    assert_eq!(attr(frame, right, top + 1), BLACK);
    assert_eq!(attr(frame, BACK_X, top + 2), WHITE);
    assert_eq!(attr(frame, BACK_X + 5, top + 2), BLACK);
    assert_eq!(attr(frame, right, top + 2), BLACK);
}

#[test]
fn the_default_button_s_label_is_white_and_the_others_black_and_yellow() {
    let (_, frames) = run(vec![Event::keyboard(KB_ESC)]);
    let (frame, top) = first_with_buttons(&frames);
    // "< Back": '<' plain, 'B' its shortcut.
    assert_eq!(attr(frame, BACK_X + 3, top + 1), BLACK);
    assert_eq!(attr(frame, BACK_X + 5, top + 1), YELLOW);
    // "Next >", the default: all white, shortcut included.
    assert_eq!(attr(frame, NEXT_X + 3, top + 1), WHITE);
    assert_eq!(attr(frame, NEXT_X + 4, top + 1), WHITE);
}

#[test]
fn the_focused_button_has_a_double_box() {
    // Tab moves the focus from the field to the first button.
    let (_, frames) = run(vec![key("Tab"), Event::keyboard(KB_ESC)]);
    let (_, top) = first_with_buttons(&frames);
    let frame = frames
        .iter()
        .rev()
        .find(|frame| text(frame, top, BACK_X, BACK_X + 1) == "╔")
        .expect("a frame with the first button focused");
    assert_eq!(text(frame, top, BACK_X, BACK_X + 12), "╔══════════╗");
    assert_eq!(text(frame, top + 1, BACK_X, BACK_X + 12), "║  < Back  ║");
    assert_eq!(text(frame, top + 2, BACK_X, BACK_X + 12), "╚══════════╝");
    assert_eq!(attr(frame, BACK_X + 5, top + 1), WHITE);
    assert_eq!(text(frame, top, NEXT_X, NEXT_X + 1), "┌");
}

#[test]
fn enter_on_a_focused_button_presses_that_button() {
    let (result, _) = run(vec![key("Tab"), Event::keyboard(KB_ENTER)]);
    assert_eq!(result, CM_BACK);
}

#[test]
fn enter_in_a_field_presses_the_default_button() {
    let (result, _) = run(vec![Event::keyboard(KB_ENTER)]);
    assert_eq!(result, CM_NEXT);
}

#[test]
fn the_shortcut_letter_presses_its_button() {
    let (result, _) = run(vec![key("Alt+B")]);
    assert_eq!(result, CM_BACK);
}

#[test]
fn a_click_on_any_row_of_a_button_presses_it() {
    let (_, frames) = run(vec![Event::keyboard(KB_ESC)]);
    let top = first_with_buttons(&frames).1;
    for row in top..top + 3 {
        let at = Point::new(BACK_X + 4, row);
        let (result, _) = run(vec![
            Event::mouse(EventType::MouseDown, at, MB_LEFT_BUTTON, false),
            Event::mouse(EventType::MouseUp, at, MB_LEFT_BUTTON, false),
            Event::keyboard(KB_ESC),
        ]);
        assert_eq!(result, CM_BACK, "row {row}");
    }
}

#[test]
fn escape_closes_the_dialog() {
    let (result, _) = run(vec![Event::keyboard(KB_ESC)]);
    assert_eq!(result, CM_CANCEL);
}
