mod handlers;
mod profile;
mod state;
mod storage;

use std::cell::RefCell;
use std::rc::Rc;

use state::AppState;
use storage::Storage;

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let storage = Rc::new(RefCell::new(
        Storage::open_default().expect("failed to open SQLite database"),
    ));
    let avatar_path = Rc::new(RefCell::new(String::new()));
    let gif_player = Rc::new(profile::GifAvatarPlayer::new());

    let ui = AppWindow::new()?;
    let state = AppState::from_storage(&storage.borrow());

    profile::hydrate_ui(&ui, &storage.borrow(), &avatar_path, &gif_player);
    state.bind_models(&ui);
    handlers::bind_all(&ui, &state, &storage, &avatar_path, &gif_player);

    let ui_weak = ui.as_weak();
    let storage_exit = storage.clone();
    let path_exit = avatar_path.clone();
    let gif_exit = gif_player.clone();
    let result = ui.run();

    gif_exit.stop();
    if let Some(ui) = ui_weak.upgrade() {
        let record = profile::snapshot_ui(&ui, &path_exit.borrow());
        let _ = storage_exit.borrow().save_profile(&record);
    }

    result
}
