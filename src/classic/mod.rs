// (C) 2026 - Enzo Lombardi

//! The Turbo Vision 2.0 look and accessories.
//!
//! For applications that want the original's behaviour rather than core's
//! modern widgets.
//!
//! The module grows submodule by submodule. So far it holds:
//!
//! - [`text`]: static text laid out as the original's `TStaticText`, with
//!   word wrapping, `\n` line breaks and `\x03` centring.
//! - [`backdrop`]: a still copy of the screen kept behind a box opened from a
//!   dialog.
//! - [`button3d`]: the raised three-row button, `T3DButton`.
//! - [`calculator`]: the four-function calculator dialog, `run_calculator`.
//! - `calendar` (feature `chrono`): the calendar dialog, `run_calendar`, which
//!   returns the day chosen.
//! - [`explode`]: the box that grows open and shrinks closed, `TExplodeDialog`.
//! - [`screen_saver`]: boxes holding your text over the screen until a key is
//!   pressed, `run_screen_saver`.
//!
//! Later submodules add the classic message box.

pub mod backdrop;
pub mod button3d;
pub mod calculator;
#[cfg(feature = "chrono")]
pub mod calendar;
pub mod explode;
pub mod msgbox;
pub mod screen_saver;
pub mod text;
