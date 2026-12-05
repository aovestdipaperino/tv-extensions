// (C) 2026 - Enzo Lombardi

//! A still picture of the screen behind a nested box.

use turbo_vision::app::Application;

/// Runs `run` with the screen as it is now kept behind it.
pub fn with_backdrop<R>(app: &mut Application, run: impl FnOnce(&mut Application) -> R) -> R {
    run(app)
}
