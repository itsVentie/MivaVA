use slint::{ComponentHandle, Model};
use std::cell::RefCell;
use std::rc::Rc;

use crate::profile;
use crate::state::{AppState, contact_from_record};
use crate::storage::{ContactRecord, Storage};
use crate::{AppWindow, Contact, Gift, VaultListItem};

pub fn bind_all(
    ui: &AppWindow,
    state: &Rc<AppState>,
    storage: &Rc<RefCell<Storage>>,
    avatar_path: &Rc<RefCell<String>>,
    gif_player: &Rc<profile::GifAvatarPlayer>,
) {
    bind_navigation(ui);
    bind_theme(ui, storage);
    bind_profile(ui, state, storage, avatar_path, gif_player);
    bind_contacts(ui, state, storage);
    bind_accounts(ui, storage);
    bind_gifts(ui, state, storage);
    bind_lists(ui, state, storage);
    refresh_accounts_ui(ui, storage);
}

fn sync_activity_safe(ui: &AppWindow, storage: &Rc<RefCell<Storage>>) {
    let storage_ref = storage.borrow();
    profile::sync_activity(ui, &storage_ref);
}

fn reload_contacts_ui(ui: &AppWindow, state: &Rc<AppState>, storage: &Rc<RefCell<Storage>>) {
    if let Ok(rows) = storage.borrow().load_contacts_full() {
        let items: Vec<Contact> = rows.iter().map(contact_from_record).collect();
        state.contacts.set_vec(items);
        state.sync_counters(ui);
    }
}

fn refresh_accounts_ui(ui: &AppWindow, storage: &Rc<RefCell<Storage>>) {
    if let Ok((github, email, sync_status)) = storage.borrow().load_accounts() {
        ui.set_profile_accounts(crate::ProfileAccounts {
            github: github.into(),
            email: email.into(),
            sync_status: sync_status.into(),
        });
    }
}

fn bind_navigation(ui: &AppWindow) {
    let ui_weak = ui.as_weak();
    ui.on_navigate(move |section| {
        if let Some(ui) = ui_weak.upgrade() {
            ui.set_active_section(section);
        }
    });
}

fn bind_theme(ui: &AppWindow, storage: &Rc<RefCell<Storage>>) {
    let ui_weak = ui.as_weak();
    let storage_theme = storage.clone();
    ui.on_set_theme(move |name| {
        let key = profile::normalize_theme_key(name.as_str());
        if let Some(ui) = ui_weak.upgrade() {
            profile::apply_theme(&ui, key);
        }
        let _ = storage_theme.borrow().set_setting("theme", key);
    });
}
fn bind_profile(
    ui: &AppWindow,
    state: &Rc<AppState>,
    storage: &Rc<RefCell<Storage>>,
    avatar_path: &Rc<RefCell<String>>,
    gif_player: &Rc<profile::GifAvatarPlayer>,
) {
    let ui_weak = ui.as_weak();
    let storage_pick = storage.clone();
    let path_pick = avatar_path.clone();
    let gif_pick = gif_player.clone();
    ui.on_pick_avatar(move || {
        if let Some(path) = profile::pick_avatar_file() {
            profile::apply_avatar(&ui_weak, &storage_pick, &path_pick, &gif_pick, path);
        }
    });

    let ui_weak = ui.as_weak();
    let state_save = state.clone();
    let storage_save = storage.clone();
    let path_save = avatar_path.clone();
    ui.on_save_profile(move || {
        if let Some(ui) = ui_weak.upgrade() {
            let record = profile::snapshot_ui(&ui, &path_save.borrow());
            if storage_save.borrow().save_profile(&record).is_ok() {
                state_save.sync_counters(&ui);
                sync_activity_safe(&ui, &storage_save);
            }
        }
    });

    let ui_weak = ui.as_weak();
    let storage_clear = storage.clone();
    let path_clear = avatar_path.clone();
    let gif_clear = gif_player.clone();
    ui.on_clear_avatar(move || {
        profile::clear_avatar(&ui_weak, &storage_clear, &path_clear, &gif_clear);
    });
}
fn bind_contacts(ui: &AppWindow, state: &Rc<AppState>, storage: &Rc<RefCell<Storage>>) {
    let ui_weak = ui.as_weak();
    ui.on_open_add_contact(move || {
        if let Some(ui) = ui_weak.upgrade() {
            ui.set_contact_modal_edit(false);
            ui.set_contact_modal_id(0);
            ui.set_contact_modal_name("".into());
            ui.set_contact_modal_email("".into());
            ui.set_contact_modal_phone("".into());
            ui.set_contact_modal_birthday("".into());
            ui.set_contact_modal_note("".into());
            ui.set_contact_modal_avatar_path("".into());
            ui.set_contact_modal_avatar(slint::Image::default());
            ui.set_contact_modal_has_avatar(false);
            ui.set_show_contact_modal(true);
        }
    });

    let ui_weak = ui.as_weak();
    ui.on_open_edit_contact(move |c| {
        if let Some(ui) = ui_weak.upgrade() {
            ui.set_contact_modal_edit(true);
            ui.set_contact_modal_id(c.id);
            ui.set_contact_modal_name(c.name);
            ui.set_contact_modal_email(c.email);
            ui.set_contact_modal_phone(c.phone);
            ui.set_contact_modal_birthday(c.birthday);
            ui.set_contact_modal_note(c.note);
            ui.set_contact_modal_avatar_path(c.avatar_path);
            ui.set_contact_modal_avatar(c.avatar);
            ui.set_contact_modal_has_avatar(c.has_avatar);
            ui.set_show_contact_modal(true);
        }
    });

    let ui_weak = ui.as_weak();
    ui.on_pick_contact_avatar(move || {
        if let Some(path) = profile::pick_avatar_file() {
            if let Some(ui) = ui_weak.upgrade() {
                if let Ok(img) = slint::Image::load_from_path(&path) {
                    let path_str = path.to_string_lossy().into_owned();
                    ui.set_contact_modal_avatar_path(path_str.into());
                    ui.set_contact_modal_avatar(img);
                    ui.set_contact_modal_has_avatar(true);
                }
            }
        }
    });

    let ui_weak = ui.as_weak();
    ui.on_clear_contact_avatar(move || {
        if let Some(ui) = ui_weak.upgrade() {
            ui.set_contact_modal_avatar_path("".into());
            ui.set_contact_modal_avatar(slint::Image::default());
            ui.set_contact_modal_has_avatar(false);
        }
    });

    let ui_weak = ui.as_weak();
    let state_save = state.clone();
    let storage_save = storage.clone();
    ui.on_save_contact(move |id, name, email, phone, birthday, note, avatar_path| {
        let name = name.trim().to_string();
        if name.is_empty() {
            return;
        }
        let rec = ContactRecord {
            id,
            name,
            email: email.trim().to_string(),
            phone: phone.trim().to_string(),
            birthday: birthday.trim().to_string(),
            note: note.trim().to_string(),
            avatar_path: avatar_path.trim().to_string(),
        };
        let ok = if id == 0 {
            storage_save.borrow().insert_contact_full(&rec).is_ok()
        } else {
            storage_save.borrow().update_contact_full(&rec).is_ok()
        };
        if ok {
            if let Some(ui) = ui_weak.upgrade() {
                reload_contacts_ui(&ui, &state_save, &storage_save);
                sync_activity_safe(&ui, &storage_save);
                ui.set_show_contact_modal(false);
            }
        }
    });

    let ui_weak = ui.as_weak();
    let state_rm = state.clone();
    let storage_rm = storage.clone();
    ui.on_remove_contact(move |id| {
        if storage_rm.borrow().delete_contact(id).is_err() {
            return;
        }
        for i in 0..state_rm.contacts.row_count() {
            if let Some(item) = state_rm.contacts.row_data(i) {
                if item.id == id {
                    state_rm.contacts.remove(i);
                    break;
                }
            }
        }
        if let Some(ui) = ui_weak.upgrade() {
            state_rm.sync_counters(&ui);
            sync_activity_safe(&ui, &storage_rm);
        }
    });
}

fn bind_accounts(ui: &AppWindow, storage: &Rc<RefCell<Storage>>) {
    let ui_weak = ui.as_weak();
    let storage_acc = storage.clone();
    ui.on_save_accounts(move |github, email, sync_status| {
        let gh = github.trim();
        let em = email.trim();
        let st = if sync_status.trim().is_empty() {
            "Local only"
        } else {
            sync_status.trim()
        };
        if storage_acc.borrow().save_accounts(gh, em, st).is_ok() {
            if let Some(ui) = ui_weak.upgrade() {
                refresh_accounts_ui(&ui, &storage_acc);
            }
        }
    });

    let ui_weak = ui.as_weak();
    let storage_sync = storage.clone();
    ui.on_toggle_account_sync(move || {
        let (gh, em, next) = {
            let guard = storage_sync.borrow();
            let (gh, em, cur) = guard.load_accounts().unwrap_or_default();
            let next = if cur == "Vault snapshot" {
                "Local only"
            } else {
                "Vault snapshot"
            };
            (gh, em, next)
        };
        if storage_sync.borrow().save_accounts(&gh, &em, next).is_ok() {
            if let Some(ui) = ui_weak.upgrade() {
                refresh_accounts_ui(&ui, &storage_sync);
            }
        }
    });

    let ui_weak = ui.as_weak();
    let storage_unlink = storage.clone();
    ui.on_unlink_github(move || {
        let (_, em, st) = storage_unlink.borrow().load_accounts().unwrap_or_default();
        if storage_unlink.borrow().save_accounts("", &em, &st).is_ok() {
            if let Some(ui) = ui_weak.upgrade() {
                refresh_accounts_ui(&ui, &storage_unlink);
            }
        }
    });

    let storage_snap = storage.clone();
    ui.on_export_vault_snapshot(move || {
        let guard = storage_snap.borrow();
        let Ok(summary) = guard.activity_summary() else {
            return;
        };
        let Ok((gh, em, st)) = guard.load_accounts() else {
            return;
        };
        let payload = format!(
            "{{\"github\":\"{}\",\"email\":\"{}\",\"sync\":\"{}\",\"contacts\":{},\"gifts_total\":{},\"gifts_done\":{},\"lists_total\":{},\"lists_done\":{}}}",
            gh.replace('"', "\\\""),
            em.replace('"', "\\\""),
            st.replace('"', "\\\""),
            summary.contacts_count,
            summary.gifts_total,
            summary.gifts_done,
            summary.lists_total,
            summary.lists_done
        );
        let out = Storage::snapshot_dir_path().join("snapshot.json");
        let _ = std::fs::write(out, payload);
    });
}

fn bind_gifts(ui: &AppWindow, state: &Rc<AppState>, storage: &Rc<RefCell<Storage>>) {
    let ui_weak = ui.as_weak();
    let state_add = state.clone();
    let storage_add = storage.clone();
    ui.on_add_gift(move |contact_name, title| {
        let title = title.trim().to_string();
        if title.is_empty() {
            return;
        }
        let contact_name = contact_name.trim().to_string();
        let Ok(id) = storage_add
            .borrow()
            .insert_gift(contact_name.as_str(), title.as_str())
        else {
            return;
        };
        state_add.gifts.push(Gift {
            id,
            contact_name: contact_name.into(),
            title: title.into(),
            done: false,
        });
        if let Some(ui) = ui_weak.upgrade() {
            state_add.sync_counters(&ui);
            sync_activity_safe(&ui, &storage_add);
        }
    });

    let ui_weak = ui.as_weak();
    let state_toggle = state.clone();
    let storage_toggle = storage.clone();
    ui.on_toggle_gift(move |id| {
        let mut updated = false;
        for i in 0..state_toggle.gifts.row_count() {
            if let Some(mut item) = state_toggle.gifts.row_data(i) {
                if item.id == id {
                    let next_done = !item.done;
                    if storage_toggle.borrow().set_gift_done(id, next_done).is_ok() {
                        item.done = next_done;
                        state_toggle.gifts.set_row_data(i, item);
                        updated = true;
                    }
                    break;
                }
            }
        }
        if updated {
            if let Some(ui) = ui_weak.upgrade() {
                sync_activity_safe(&ui, &storage_toggle);
            }
        }
    });
}

fn bind_lists(ui: &AppWindow, state: &Rc<AppState>, storage: &Rc<RefCell<Storage>>) {
    let ui_weak = ui.as_weak();
    let state_add = state.clone();
    let storage_add = storage.clone();
    ui.on_add_list_item(move |list_name, text| {
        let text = text.trim().to_string();
        if text.is_empty() {
            return;
        }
        let trimmed_list = list_name.trim();
        let normalized_list: slint::SharedString = if trimmed_list.is_empty() {
            "General".into()
        } else {
            trimmed_list.into()
        };
        let Ok(id) = storage_add
            .borrow()
            .insert_list_item(normalized_list.as_str(), text.as_str())
        else {
            return;
        };
        state_add.list_items.push(VaultListItem {
            id,
            list_name: normalized_list,
            text: text.into(),
            done: false,
        });
        if let Some(ui) = ui_weak.upgrade() {
            state_add.sync_counters(&ui);
            sync_activity_safe(&ui, &storage_add);
        }
    });

    let ui_weak = ui.as_weak();
    let state_toggle = state.clone();
    let storage_toggle = storage.clone();
    ui.on_toggle_list_item(move |id| {
        let mut updated = false;
        for i in 0..state_toggle.list_items.row_count() {
            if let Some(mut item) = state_toggle.list_items.row_data(i) {
                if item.id == id {
                    let next_done = !item.done;
                    if storage_toggle
                        .borrow()
                        .set_list_item_done(id, next_done)
                        .is_ok()
                    {
                        item.done = next_done;
                        state_toggle.list_items.set_row_data(i, item);
                        updated = true;
                    }
                    break;
                }
            }
        }
        if updated {
            if let Some(ui) = ui_weak.upgrade() {
                sync_activity_safe(&ui, &storage_toggle);
            }
        }
    });
}
