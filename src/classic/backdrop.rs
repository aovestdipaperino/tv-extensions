// (C) 2026 - Enzo Lombardi

//! A still picture of the screen behind a nested box.
//!
//! It makes a box opened from inside a dialog show over that dialog, as in
//! the original.
//!
//! A modal loop draws the desktop and then its own view. A dialog run with
//! turbo-vision's modal run is not on the desktop, so a box it opens would
//! otherwise be drawn over the bare desktop. [`with_backdrop`] puts a copy
//! of what the screen shows (the dialog with its shadow) on the desktop
//! while the box runs, and takes it away afterwards.
//!
//! The copy is a desktop child, which turbo-vision can remove again, so
//! nothing is left behind and repeated calls do not pile up.

use std::panic::{self, AssertUnwindSafe};

use turbo_vision::app::Application;
use turbo_vision::core::draw::Cell;
use turbo_vision::core::event::Event;
use turbo_vision::core::geometry::Rect;
use turbo_vision::core::palette::Palette;
use turbo_vision::terminal::Terminal;
use turbo_vision::views::view::{View, ViewCore};

/// The desktop's part of the screen as it was, drawn back unchanged. It
/// takes no focus and no events.
struct Backdrop {
    core: ViewCore,
    rows: Vec<Vec<Cell>>,
}

impl View for Backdrop {
    fn core(&self) -> &ViewCore {
        &self.core
    }

    fn core_mut(&mut self) -> &mut ViewCore {
        &mut self.core
    }

    fn draw(&mut self, terminal: &mut Terminal) {
        for (y, row) in (0..).zip(&self.rows) {
            terminal.write_line(0, y, row);
        }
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

/// Runs `run` (which opens a nested box) with the screen kept behind it.
///
/// The picture is the terminal's last drawn frame over the desktop's
/// area, shadows included; draw the parent dialog first if it changed
/// since. The picture is removed whatever `run` returns, and also when
/// it panics, before the panic goes on.
pub fn with_backdrop<R>(app: &mut Application, run: impl FnOnce(&mut Application) -> R) -> R {
    let area = app.desktop.bounds();
    let rows = (area.a.y..area.b.y)
        .map(|y| {
            (area.a.x..area.b.x)
                .filter_map(|x| app.terminal.read_cell(x, y))
                .collect()
        })
        .collect();
    let backdrop = Backdrop {
        // Desktop children are placed from the desktop's own origin.
        core: ViewCore::new(Rect::new(0, 0, area.width(), area.height())),
        rows,
    };
    let id = app.desktop.add(backdrop);
    // The guard of a panic: `run` holds the application, so the picture
    // is taken away after unwinding out of it, then the panic resumes.
    let result = panic::catch_unwind(AssertUnwindSafe(|| run(app)));
    app.desktop.remove_child_by_id(id);
    result.unwrap_or_else(|payload| panic::resume_unwind(payload))
}
