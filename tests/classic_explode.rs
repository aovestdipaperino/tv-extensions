// (C) 2026 - Enzo Lombardi

//! The classic explode effect: the box opens from, and closes back to, a 4 by
//! 2 box in its middle.

use std::io::Write as _;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::Duration;

use turbo_vision::app::Application;
use turbo_vision::core::draw::Cell;
use turbo_vision::core::geometry::Rect;
use turbo_vision::terminal::Terminal;
use turbo_vision::test_util::test_terminal;
use tv_extensions::classic::explode::{exploding, set_explode_delay};

/// Ends the test binary if a test hangs.
struct Watchdog {
    _disarm: Sender<()>,
}

fn watchdog() -> Watchdog {
    let test = std::thread::current().name().unwrap_or("<test>").to_owned();
    let (disarm, armed) = mpsc::channel::<()>();
    std::thread::spawn(move || {
        if armed.recv_timeout(Duration::from_secs(20)) == Err(RecvTimeoutError::Timeout) {
            let _ = writeln!(std::io::stderr(), "test `{test}` hung");
            std::process::exit(101);
        }
    });
    Watchdog { _disarm: disarm }
}

fn screen(terminal: &Terminal) -> Vec<String> {
    (0..25)
        .map(|y| {
            (0..80)
                .map(|x| terminal.read_cell(x, y).map_or(' ', |cell: Cell| cell.ch))
                .collect()
        })
        .collect()
}

fn slice(rows: &[String], y: usize, from: usize, to: usize) -> String {
    rows[y].chars().skip(from).take(to - from).collect()
}

#[test]
fn the_box_opens_from_and_closes_to_the_smallest_box_in_its_middle() {
    let _watchdog = watchdog();
    set_explode_delay(Duration::ZERO);
    let mut app = Application::with_terminal(test_terminal(80, 25));
    let bounds = Rect::new(20, 7, 60, 17);
    let mut seen_open = None;

    let answer = exploding(&mut app, bounds, "Box", &|_| {}, |app, _dialog| {
        seen_open = Some(screen(&app.terminal));
        7
    });

    assert_eq!(answer, 7);
    // The box grew to its full size before `run` was called.
    let open = seen_open.unwrap();
    assert_eq!(slice(&open, 7, 20, 22), "╔═");
    assert_eq!(slice(&open, 16, 20, 22), "╚═");
    assert_eq!(slice(&open, 7, 58, 60), "═╗");
    // The last size drawn is the 4 by 2 box in the middle (x 40..44, y 12..14).
    let closed = screen(&app.terminal);
    assert_eq!(slice(&closed, 12, 40, 44), "╔══╗");
    assert_eq!(slice(&closed, 13, 40, 44), "╚══╝");
    assert!(!slice(&closed, 7, 20, 40).contains('╔'));
}
