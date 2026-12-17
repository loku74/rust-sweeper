mod game;
mod map;
mod settings;
mod ui;

use gpui::*;
use gpui_platform::application;

use game::Game;
use settings::Difficulty;
use ui::theme::Theme;

fn main() {
    application().run(|cx| {
        cx.set_global(Theme::dark());

        cx.open_window(WindowOptions::default(), |_, cx| {
            cx.new(|_| Game::new(Difficulty::Beginner))
        })
        // The window opens asynchronously; let the task run on its own and log any error.
        .detach_and_log_err(cx);

        // Bring the app to the front when it starts.
        cx.activate(true);
    });
}
