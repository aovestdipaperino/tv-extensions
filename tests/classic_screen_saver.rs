// (C) 2026 - Enzo Lombardi

//! The classic screen saver: boxes until a key, which is swallowed.

use std::io::Write as _;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::Duration;

use turbo_vision::app::Application;
use turbo_vision::core::event::{Event, KB_ENTER};
use turbo_vision::test_util::test_terminal;
use tv_extensions::classic::screen_saver::run_screen_saver;
use tv_extensions::host;

/// Ends the test binary if the test runs past 20 s: a saver that never
/// returns would otherwise block `cargo test` for good.
struct Watchdog {
    _disarm: Sender<()>,
}

fn watchdog() -> Watchdog {
    let test = std::thread::current().name().unwrap_or("<test>").to_owned();
    let (disarm, armed) = mpsc::channel::<()>();
    std::thread::spawn(move || {
        if armed.recv_timeout(Duration::from_secs(20)) == Err(RecvTimeoutError::Timeout) {
            let _ = writeln!(std::io::stderr(), "test `{test}` never returned");
            std::process::exit(101);
        }
    });
    Watchdog { _disarm: disarm }
}

fn screen_text(app: &Application, width: i16, height: i16) -> String {
    (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .map(|(x, y)| app.terminal.read_cell(x, y).map_or(' ', |cell| cell.ch))
        .collect()
}

#[test]
fn a_key_queued_up_front_still_shows_one_box_and_is_swallowed() {
    let _watchdog = watchdog();
    let mut app = Application::with_terminal(test_terminal(80, 25));
    app.terminal
        .event_injector()
        .send(Event::keyboard(KB_ENTER))
        .unwrap();

    run_screen_saver(&mut app, "Demo");

    assert!(
        screen_text(&app, 80, 25).contains("Demo"),
        "no box was drawn"
    );
    // The key was consumed by the saver, nothing is left for the caller.
    assert!(app.poll_event_or_quit().is_none());
}

#[test]
fn it_returns_when_the_application_is_quitting() {
    let _watchdog = watchdog();
    let mut app = Application::with_terminal(test_terminal(80, 25));
    app.running = false;
    run_screen_saver(&mut app, "Demo");
}

#[test]
fn a_host_driven_application_returns_at_once_without_drawing() {
    let _watchdog = watchdog();
    let (mut app, _input) = host::app(80, 25);
    run_screen_saver(&mut app, "Demo");
    assert!(!screen_text(&app, 80, 25).contains("Demo"));
}
