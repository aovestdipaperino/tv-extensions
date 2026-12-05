// (C) 2026 - Enzo Lombardi

//! The opening and closing effect for boxes, `TExplodeDialog` (`texpdlg.cpp`).
//!
//! `TExplodeDialog` is an add-on class written in the style of Turbo Vision
//! 2.0, not part of Borland's library itself.
//!
//! The box grows from a small box in its middle, one cell on every side at a
//! time, and shrinks back when it closes. The original drew each size as
//! fast as the machine could; here each size stays on screen for
//! [`explode_delay`], kept per thread so tests that set it to zero cannot
//! race each other.

use std::cell::Cell as StdCell;
use std::time::Duration;

use turbo_vision::app::Application;
use turbo_vision::core::draw::Cell;
use turbo_vision::core::geometry::Rect;
use turbo_vision::views::View;
use turbo_vision::views::dialog::Dialog;

/// How long each size stays on screen by default.
pub const DEFAULT_DELAY: Duration = Duration::from_millis(10);

thread_local! {
    static DELAY: StdCell<Duration> = const { StdCell::new(DEFAULT_DELAY) };
}

/// Sets how long each size of the effect stays on screen; zero for tests.
pub fn set_explode_delay(delay: Duration) {
    DELAY.with(|d| d.set(delay));
}

/// How long each size of the effect stays on screen.
#[must_use]
pub fn explode_delay() -> Duration {
    DELAY.with(StdCell::get)
}

/// The smallest box: four columns by two rows from the middle of `bounds`,
/// cut down and moved back inside `bounds` when it is narrower than seven
/// columns or shorter than three rows, so both effects always end.
fn smallest(bounds: Rect) -> Rect {
    let width = bounds.width().clamp(0, 4);
    let height = bounds.height().clamp(0, 2);
    let x = (bounds.a.x + bounds.width() / 2).min(bounds.b.x - width);
    let y = (bounds.a.y + bounds.height() / 2).min(bounds.b.y - height);
    Rect::new(x, y, x + width, y + height)
}

/// The sizes the box takes while it opens, the last being `bounds`.
#[must_use]
pub fn explode_steps(bounds: Rect) -> Vec<Rect> {
    let mut r = smallest(bounds);
    let mut steps = Vec::new();
    while r != bounds {
        steps.push(r);
        if r.a.x > bounds.a.x {
            r.a.x -= 1;
        }
        if r.b.x < bounds.b.x {
            r.b.x += 1;
        }
        if r.a.y > bounds.a.y {
            r.a.y -= 1;
        }
        if r.b.y < bounds.b.y {
            r.b.y += 1;
        }
    }
    steps.push(r);
    steps
}

/// The sizes the box takes while it closes, from `bounds` to the smallest.
#[must_use]
pub fn implode_steps(bounds: Rect) -> Vec<Rect> {
    let target = smallest(bounds);
    let mut r = bounds;
    let mut steps = Vec::new();
    while r != target {
        steps.push(r);
        if r.a.x < target.a.x {
            r.a.x += 1;
        }
        if r.b.x > target.b.x {
            r.b.x -= 1;
        }
        if r.a.y < target.a.y {
            r.a.y += 1;
        }
        if r.b.y > target.b.y {
            r.b.y -= 1;
        }
    }
    steps.push(r);
    steps
}

/// The screen as it is, to draw each size over.
fn snapshot(app: &Application) -> Vec<Vec<Cell>> {
    let (width, height) = app.terminal.size();
    (0..height)
        .map(|y| {
            (0..width)
                .filter_map(|x| app.terminal.read_cell(x, y))
                .collect()
        })
        .collect()
}

/// Draws each of `steps` over `screen`: a box titled `title` holding what
/// `build` adds, placed from the box's own corner and cut at its edges, as
/// the original's controls stayed put while the box changed size.
fn animate(
    app: &mut Application,
    screen: &[Vec<Cell>],
    steps: &[Rect],
    title: &str,
    build: &dyn Fn(&mut Dialog),
) {
    for &bounds in steps {
        for (y, row) in (0..).zip(screen) {
            app.terminal.write_line(0, y, row);
        }
        let mut dialog = Dialog::new(bounds, title);
        build(&mut dialog);
        app.terminal.push_origin(bounds.a);
        dialog.draw(&mut app.terminal);
        app.terminal.pop_origin();
        // The effect is only a show; a failed flush must not stop it.
        let _ = app.terminal.flush();
        let delay = explode_delay();
        if !delay.is_zero() {
            std::thread::sleep(delay);
        }
    }
}

/// Runs a box with the explode and implode effect.
///
/// Runs the box at `bounds` titled `title`, its controls added by `build`,
/// growing it open first and shrinking it closed after: `run` gets the
/// full box and returns what the box answered.
pub fn exploding<R>(
    app: &mut Application,
    bounds: Rect,
    title: &str,
    build: &dyn Fn(&mut Dialog),
    run: impl FnOnce(&mut Application, &mut Dialog) -> R,
) -> R {
    app.draw();
    let screen = snapshot(app);
    animate(app, &screen, &explode_steps(bounds), title, build);
    let mut dialog = Dialog::new(bounds, title);
    build(&mut dialog);
    let result = run(app, &mut dialog);
    animate(app, &screen, &implode_steps(bounds), title, build);
    app.needs_redraw();
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_box_grows_one_cell_a_side_from_the_middle() {
        let bounds = Rect::new(10, 6, 66, 18);
        let steps = explode_steps(bounds);
        assert_eq!(steps[0], Rect::new(38, 12, 42, 14));
        assert_eq!(steps[1], Rect::new(37, 11, 43, 15));
        assert_eq!(*steps.last().unwrap(), bounds);
        // 28 columns to the left edge.
        assert_eq!(steps.len(), 29);
    }

    #[test]
    fn the_box_shrinks_back_to_the_smallest() {
        let bounds = Rect::new(20, 6, 56, 18);
        let steps = implode_steps(bounds);
        assert_eq!(steps[0], bounds);
        assert_eq!(*steps.last().unwrap(), Rect::new(38, 12, 42, 14));
    }

    #[test]
    fn small_boxes_open_and_close_in_a_finite_number_of_steps() {
        for bounds in [Rect::new(5, 5, 11, 7), Rect::new(5, 5, 6, 6)] {
            let open = explode_steps(bounds);
            assert_eq!(*open.last().unwrap(), bounds);
            assert!(open.len() <= 8, "{open:?}");
            let close = implode_steps(bounds);
            assert_eq!(close[0], bounds);
            assert!(close.len() <= 8, "{close:?}");
            assert_eq!(*close.last().unwrap(), smallest(bounds));
            let inside = |r: &Rect| {
                r.a.x >= bounds.a.x
                    && r.a.y >= bounds.a.y
                    && r.b.x <= bounds.b.x
                    && r.b.y <= bounds.b.y
            };
            assert!(open.iter().chain(&close).all(inside));
        }
    }
}
