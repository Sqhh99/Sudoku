//! Desktop Sudoku player, trainer and analyzer.

// Release builds on Windows are GUI apps: don't open a console window.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod actions;
mod assets;
mod game;
mod i18n;
mod menus;
mod persistence;
mod settings;
#[cfg(feature = "snapshot")]
mod snapshot;
mod theme;
mod ui;

use actions::Quit;
use gpui::{App, Bounds, TitlebarOptions, WindowBounds, WindowOptions, point, prelude::*, px, size};
use i18n::Locale;
use settings::Settings;
use theme::{Appearance, Theme};
use ui::app::SudokuApp;

fn main() {
    gpui_platform::application()
        .with_assets(assets::Assets)
        .run(|cx: &mut App| {
            let settings = Settings::load();
            cx.set_global(Locale(settings.language));
            cx.set_reduce_motion(!settings.animations);
            actions::bind_keys(cx);
            cx.on_action(|_: &Quit, cx| cx.quit());
            menus::install(cx);

            let bounds = Bounds::centered(None, size(px(1180.), px(860.)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some(i18n::tr(cx).app_name.into()),
                    appears_transparent: true,
                    traffic_light_position: Some(point(px(18.), px(18.))),
                }),
                window_min_size: Some(size(px(640.), px(640.))),
                ..Default::default()
            };
            // Scripted snapshot runs must not touch the player's saved state.
            let persist = !(cfg!(feature = "snapshot") && std::env::var_os("SUDOKU_SNAPSHOT").is_some());
            let window = cx.open_window(options, move |window, cx| {
                let appearance = settings
                    .appearance
                    .unwrap_or(Appearance::from_window(window.appearance()));
                cx.set_global(Theme::new(appearance));
                cx.new(|cx| SudokuApp::new(settings, persist, window, cx))
            });
            #[cfg(feature = "snapshot")]
            if let Ok(spec) = std::env::var("SUDOKU_SNAPSHOT") {
                cx.spawn(async move |cx| {
                    if let Ok(handle) = window.await {
                        cx.update(|cx| snapshot::start(handle, spec, cx));
                    }
                })
                .detach();
                cx.activate(true);
                return;
            }
            window.detach_and_log_err(cx);
            cx.activate(true);
        });
}
