// (C) 2026 - Enzo Lombardi

//! The Turbo Vision 2.0 look and accessories.
//!
//! For applications that want the original's behaviour rather than core's
//! modern widgets. Some parts are add-on classes in the style of Turbo
//! Vision 2.0 rather than Borland's own, and the screen saver is an
//! application's own.
//!
//! It holds:
//!
//! - [`text`]: static text laid out as the original's `TStaticText`, with
//!   word wrapping, `\n` line breaks and `\x03` centring.
//! - [`backdrop`]: a still copy of the screen kept behind a box opened from a
//!   dialog.
//! - [`button3d`]: the raised three-row button, `T3DButton`, an add-on class in
//!   the 2.0 style.
//! - [`msgbox`]: `messageBox` and `inputBox`, the 40 by 9 and 60 by 8 boxes.
//! - [`calculator`]: the four-function calculator dialog, `run_calculator`.
//! - `calendar` (feature `chrono`): the 2.0 demo's calendar dialog, modified to
//!   select the day after today, `run_calendar`, which returns the day chosen.
//! - [`explode`]: the box that grows open and shrinks closed, `TExplodeDialog`,
//!   an add-on class in the 2.0 style.
//! - [`screen_saver`]: boxes holding your text over the screen until a key is
//!   pressed, `run_screen_saver`, an application's own saver.

pub mod backdrop;
pub mod button3d;
pub mod calculator;
#[cfg(feature = "chrono")]
#[cfg_attr(docsrs, doc(cfg(feature = "chrono")))]
pub mod calendar;
pub mod explode;
pub mod msgbox;
pub mod screen_saver;
pub mod text;
