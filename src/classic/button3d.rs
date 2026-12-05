// (C) 2026 - Enzo Lombardi

//! Turbo Vision 2.0's raised button, `T3DButton`.
//!
//! A stub: draws nothing yet.

use turbo_vision::core::command::CommandId;
use turbo_vision::core::event::Event;
use turbo_vision::core::geometry::Rect;
use turbo_vision::core::palette::Palette;
use turbo_vision::terminal::Terminal;
use turbo_vision::views::button::Button;
use turbo_vision::views::view::{View, ViewCore};

/// A button drawn as the original's `T3DButton`.
pub struct Button3D {
    inner: Button,
}

impl std::fmt::Debug for Button3D {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Button3D")
            .field("command", &self.inner.command())
            .finish_non_exhaustive()
    }
}

impl Button3D {
    /// A button filling `bounds`, three rows tall, with `title` inside.
    #[must_use]
    pub fn new(bounds: Rect, title: &str, command: CommandId, is_default: bool) -> Self {
        Self {
            inner: Button::new(bounds, title, command, is_default),
        }
    }
}

impl View for Button3D {
    fn core(&self) -> &ViewCore {
        self.inner.core()
    }

    fn core_mut(&mut self) -> &mut ViewCore {
        self.inner.core_mut()
    }

    fn draw(&mut self, _terminal: &mut Terminal) {}

    fn handle_event(&mut self, event: &mut Event) {
        self.inner.handle_event(event);
    }

    fn can_focus(&self) -> bool {
        self.inner.can_focus()
    }

    fn set_focus(&mut self, focused: bool) {
        self.inner.set_focus(focused);
    }

    fn get_palette(&self) -> Option<Palette> {
        None
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self.inner.as_any()
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self.inner.as_any_mut()
    }
}
