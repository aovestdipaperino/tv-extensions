//! The classic (Turbo Vision 2.0) components in one menu-driven application.
//!
//! Run with:
//!   `cargo run --example classic --features native,chrono`
//!
//! The Demo menu opens the message box, the input box, the calculator, the
//! calendar, an exploding about box and the screen saver.

// (C) 2026 - Enzo Lombardi

use turbo_vision::app::{AppHandler, Application, ModalTick};
use turbo_vision::core::command::{CM_OK, CM_QUIT, CommandId};
use turbo_vision::core::event::Event;
use turbo_vision::core::geometry::Rect;
use turbo_vision::core::menu_data::{Menu, MenuItem, MenuItemBuilder};
use turbo_vision::core::status_data::StatusItemBuilder;
use turbo_vision::views::GroupLike;
use turbo_vision::views::dialog::Dialog;
use turbo_vision::views::menu_bar::{MenuBar, SubMenu};
use turbo_vision::views::status_line::StatusLine;
use tv_extensions::classic::button3d::Button3D;
use tv_extensions::classic::calculator::run_calculator;
use tv_extensions::classic::calendar::run_calendar;
use tv_extensions::classic::explode::exploding;
use tv_extensions::classic::msgbox::{Buttons, Kind, centered, input_box, message_box};
use tv_extensions::classic::screen_saver::run_screen_saver;
use tv_extensions::classic::text::{CENTRE, Text};

const CM_MESSAGE: CommandId = 1000;
const CM_ASK: CommandId = 1001;
const CM_CALCULATOR: CommandId = 1002;
const CM_CALENDAR: CommandId = 1003;
const CM_ABOUT: CommandId = 1004;
const CM_SAVER: CommandId = 1005;

fn menu_item(text: &str, command: CommandId) -> MenuItem {
    MenuItemBuilder::new().text(text).command(command).build()
}

fn build_menu_bar(width: i16) -> MenuBar {
    let demo = Menu::from_items(vec![
        menu_item("~M~essage box", CM_MESSAGE),
        menu_item("~I~nput box", CM_ASK),
        menu_item("~C~alculator", CM_CALCULATOR),
        menu_item("Cal~e~ndar", CM_CALENDAR),
        menu_item("~A~bout", CM_ABOUT),
        menu_item("~S~creen saver", CM_SAVER),
        MenuItem::separator(),
        MenuItemBuilder::new()
            .text("E~x~it")
            .command(CM_QUIT)
            .key("Alt+X")
            .build(),
    ]);
    let mut bar = MenuBar::new(Rect::new(0, 0, width, 1));
    bar.add_submenu(SubMenu::new("~D~emo", demo));
    bar
}

fn build_status_line(width: i16, height: i16) -> StatusLine {
    StatusLine::new(
        Rect::new(0, height - 1, width, height),
        vec![
            StatusItemBuilder::new()
                .text("~Alt-X~ Exit")
                .key("Alt+X")
                .command(CM_QUIT)
                .build(),
        ],
    )
}

/// The about box: the original's `TExplodeDialog`, opened and closed with
/// the explode effect, holding centred text and a 3D button.
fn about(app: &mut Application) {
    let bounds = centered(app, 40, 11);
    let build = |dialog: &mut Dialog| {
        dialog.add(Text::new(
            Rect::new(2, 2, 36, 6),
            &format!("{CENTRE}Classic demo\n\n{CENTRE}Turbo Vision 2.0 look"),
        ));
        dialog.add(Button3D::new(Rect::new(14, 6, 24, 9), "OK", CM_OK, true));
    };
    exploding(app, bounds, "About", &build, |app, dialog| {
        dialog.prepare_modal(app);
        app.execute_modal(dialog, |_, _| ModalTick::Continue);
    });
}

struct Demo;

impl AppHandler for Demo {
    fn handle_command(
        &mut self,
        app: &mut Application,
        command: CommandId,
        _event: &Event,
    ) -> bool {
        match command {
            CM_MESSAGE => {
                message_box(app, "Delete the file?", Kind::Confirmation, Buttons::YES_NO);
            }
            CM_ASK => {
                let answer = input_box(app, "Search", "~N~ame", "", 40);
                let text = answer.map_or_else(
                    || "Cancelled".to_string(),
                    |name| format!("You entered: {name}"),
                );
                message_box(app, &text, Kind::Information, Buttons::OK);
            }
            CM_CALCULATOR => run_calculator(app),
            CM_CALENDAR => {
                let today = chrono::Local::now().date_naive();
                if let Some(day) = run_calendar(app, today) {
                    message_box(
                        app,
                        &format!("Chosen: {day}"),
                        Kind::Information,
                        Buttons::OK,
                    );
                }
            }
            CM_ABOUT => about(app),
            CM_SAVER => run_screen_saver(app, "Classic demo"),
            _ => return false,
        }
        true
    }
}

fn main() -> turbo_vision::core::error::Result<()> {
    // Follow the locale of the environment; the crate's own texts register
    // themselves on first use.
    turbo_vision::i18n::set_locale_from_env();
    let mut app = Application::new()?;
    let (width, height) = app.terminal.size();
    app.set_menu_bar(build_menu_bar(width));
    app.set_status_line(build_status_line(width, height));
    app.run_with(&mut Demo);
    Ok(())
}
