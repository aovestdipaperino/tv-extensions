// (C) 2026 - Enzo Lombardi

//! The classic screen saver: boxes until a key, which is swallowed.

use turbo_vision::app::Application;
use turbo_vision::core::event::{Event, KB_ENTER};
use turbo_vision::test_util::test_terminal;
use tv_extensions::classic::screen_saver::run_screen_saver;
use tv_extensions::host;

fn screen_text(app: &Application, width: i16, height: i16) -> String {
    (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .map(|(x, y)| app.terminal.read_cell(x, y).map_or(' ', |cell| cell.ch))
        .collect()
}

#[test]
fn a_key_queued_up_front_still_shows_one_box_and_is_swallowed() {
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
    let mut app = Application::with_terminal(test_terminal(80, 25));
    app.running = false;
    run_screen_saver(&mut app, "Demo");
}

#[test]
fn a_host_driven_application_returns_at_once_without_drawing() {
    let (mut app, _input) = host::app(80, 25);
    run_screen_saver(&mut app, "Demo");
    assert!(!screen_text(&app, 80, 25).contains("Demo"));
}
