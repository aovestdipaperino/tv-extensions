# Classic components

`classic` brings back the look and the accessories of Turbo Vision 2.0, for
applications that want the original's behaviour rather than core's modern
widgets. It is always available, with no feature flag; the calendar needs
`chrono`, which is on by default. The module builds for `wasm32-wasip1`.

Every text the components show goes through the crate's translations, in
English, Spanish and Catalan; the message box titles and buttons are
turbo-vision's own, so they follow its locale.

`cargo run --example classic --features native,chrono` opens each component
from a menu.

## Static text

`classic::text::Text` is the original's `TStaticText`: it wraps words at the
view's width, breaks lines at `\n`, and centres a line that starts with
`CENTRE` (`\x03`). `layout` gives the same lines as data.

```rust
use turbo_vision::core::geometry::Rect;
use tv_extensions::classic::text::{CENTRE, Text};

let text = Text::new(Rect::new(2, 2, 36, 6), &format!("{CENTRE}Title\n\nBody text that wraps."));
```

## 3D button

`classic::button3d::Button3D` is `T3DButton`: three rows high, with light and
dark edges that make it look raised, a double box when focused, and no
shadow.

```rust
use turbo_vision::core::command::CM_OK;
use turbo_vision::core::geometry::Rect;
use tv_extensions::classic::button3d::Button3D;

let ok = Button3D::new(Rect::new(14, 6, 24, 9), "OK", CM_OK, true);
```

## Message box and input box

`classic::msgbox` has `messageBox` and `inputBox`. They differ from core's:
the text starts on the second row, the buttons are ten columns wide on the
third row from the bottom, and no button is the default, so Enter presses the
focused one. `message_box` is 40 by 9 and grows for longer text; `input_box`
is 60 by 8.

```rust,ignore
use tv_extensions::classic::msgbox::{Buttons, Kind, input_box, message_box};

let answer = message_box(&mut app, "Delete the file?", Kind::Confirmation, Buttons::YES_NO);
let name = input_box(&mut app, "Search", "~N~ame", "", 40); // None on Cancel or Esc
```

`message_box_rect` places a box where you say, and `centered` gives the
rectangle in the middle of the desktop.

## Exploding box

`classic::explode::exploding` is `TExplodeDialog`: the box grows from a 4 by
2 box in its middle, you run it, and it shrinks back when it closes.
`set_explode_delay` changes the pause between frames (10 ms by default; zero
turns the effect into a jump).

```rust,ignore
use turbo_vision::app::ModalTick;
use tv_extensions::classic::explode::exploding;
use tv_extensions::classic::msgbox::centered;

let bounds = centered(&app, 40, 11);
exploding(&mut app, bounds, "About", &|dialog| { /* add the controls */ }, |app, dialog| {
    dialog.prepare_modal(app);
    app.execute_modal(dialog, |_, _| ModalTick::Continue);
});
```

## Backdrop

`classic::backdrop::with_backdrop` keeps a still copy of the screen on the
desktop while a box opens over a dialog, as the original's boxes did when
opened from a dialog; it is removed afterwards, even on a panic.

```rust,ignore
use tv_extensions::classic::backdrop::with_backdrop;

with_backdrop(&mut app, |app| message_box(app, "Saved", Kind::Information, Buttons::OK));
```

## Calculator

`run_calculator` opens `TCalculator`, the accessory with twenty buttons, a
six-decimal display and "Error" until C is pressed, at the right of the
desktop. `Calc` is the same engine without a view. It closes with Esc.

```rust,ignore
tv_extensions::classic::calculator::run_calculator(&mut app);
```

## Calendar (feature `chrono`)

`run_calendar` opens `TCalendarWindow`: PgUp and PgDn (or the arrows in the
title) change the month, the day after today is selected first, and Enter or
a double click returns the day chosen. Month lengths follow the Gregorian
rule, where the original treated every fourth year as a leap year.

```rust,ignore
let today = chrono::Local::now().date_naive();
if let Some(day) = tv_extensions::classic::calendar::run_calendar(&mut app, today) {
    // `day` is a NaiveDate
}
```

## Screen saver

`run_screen_saver` is the original's saver: boxes holding your text appear in
random colours at random places until a key is pressed, which is swallowed.
When to start it is yours; call it from an idle handler after your delay
without input.

```rust,ignore
tv_extensions::classic::screen_saver::run_screen_saver(&mut app, "Classic demo");
```
