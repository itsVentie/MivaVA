use slint::{Model, ModelRc, VecModel};
use std::path::Path;
use std::rc::Rc;

use crate::storage::{ContactRecord, Storage};
use crate::{AppWindow, Contact, Gift, VaultListItem};

pub struct AppState {
    pub contacts: Rc<VecModel<Contact>>,
    pub gifts: Rc<VecModel<Gift>>,
    pub list_items: Rc<VecModel<VaultListItem>>,
}

pub fn contact_from_record(rec: &ContactRecord) -> Contact {
    let (avatar, has_avatar) = if !rec.avatar_path.is_empty() {
        if let Ok(img) = slint::Image::load_from_path(Path::new(&rec.avatar_path)) {
            (img, true)
        } else {
            (slint::Image::default(), false)
        }
    } else {
        (slint::Image::default(), false)
    };

    Contact {
        id: rec.id,
        name: rec.name.clone().into(),
        email: rec.email.clone().into(),
        phone: rec.phone.clone().into(),
        birthday: rec.birthday.clone().into(),
        note: rec.note.clone().into(),
        avatar_path: rec.avatar_path.clone().into(),
        avatar,
        has_avatar,
    }
}

impl AppState {
    pub fn from_storage(storage: &Storage) -> Rc<Self> {
        let contacts = storage
            .load_contacts_full()
            .unwrap_or_default()
            .iter()
            .map(contact_from_record)
            .collect::<Vec<_>>();
        let gifts = storage.load_gifts().unwrap_or_default();
        let list_items = storage.load_list_items().unwrap_or_default();

        Rc::new(Self {
            contacts: Rc::new(VecModel::from(contacts)),
            gifts: Rc::new(VecModel::from(gifts)),
            list_items: Rc::new(VecModel::from(list_items)),
        })
    }

    pub fn bind_models(&self, ui: &AppWindow) {
        ui.set_contacts(ModelRc::from(self.contacts.clone()));
        ui.set_gifts(ModelRc::from(self.gifts.clone()));
        ui.set_list_items(ModelRc::from(self.list_items.clone()));
        self.sync_counters(ui);
    }

    pub fn sync_counters(&self, ui: &AppWindow) {
        ui.set_contacts_count(self.contacts.row_count() as i32);
        ui.set_gifts_count(self.gifts.row_count() as i32);
        ui.set_lists_count(self.list_items.row_count() as i32);
    }
}
