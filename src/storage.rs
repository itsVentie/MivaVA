use rusqlite::{Connection, OptionalExtension, Result as SqlResult, params};
use std::fs;
use std::path::PathBuf;

use crate::{Gift, VaultListItem};

pub struct ProfileRecord {
    pub full_name: String,
    pub display_name: String,
    pub email: String,
    pub phone: String,
    pub birth_date: String,
    pub location: String,
    pub bio: String,
    pub avatar_path: String,
    pub compact_mode: bool,
    pub auto_lock: bool,
}

pub struct ActivitySummary {
    pub contacts_count: i64,
    pub gifts_total: i64,
    pub gifts_done: i64,
    pub lists_total: i64,
    pub lists_done: i64,
    pub db_path: String,
}

pub struct ContactRecord {
    pub id: i32,
    pub name: String,
    pub email: String,
    pub phone: String,
    pub birthday: String,
    pub note: String,
    pub avatar_path: String,
}

impl Default for ProfileRecord {
    fn default() -> Self {
        Self {
            full_name: String::new(),
            display_name: String::new(),
            email: String::new(),
            phone: String::new(),
            birth_date: String::new(),
            location: String::new(),
            bio: String::new(),
            avatar_path: String::new(),
            compact_mode: false,
            auto_lock: true,
        }
    }
}

pub struct Storage {
    conn: Connection,
}

impl Storage {
    pub fn open_default() -> SqlResult<Self> {
        let path = Self::db_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let conn = Connection::open(path)?;
        let storage = Self { conn };
        storage.migrate()?;
        Ok(storage)
    }

    fn db_path() -> PathBuf {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home)
                .join(".local")
                .join("share")
                .join("mivava")
                .join("vault.db");
        }
        if let Ok(appdata) = std::env::var("APPDATA") {
            return PathBuf::from(appdata).join("MivaVa").join("vault.db");
        }
        PathBuf::from("vault.db")
    }

    fn has_column(&self, table: &str, column: &str) -> SqlResult<bool> {
        let sql = format!("PRAGMA table_info({table})");
        let mut stmt = self.conn.prepare(&sql)?;
        let cols = stmt.query_map([], |row| row.get::<_, String>(1))?;
        for col in cols {
            if col? == column {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn ensure_column(&self, table: &str, column: &str, ddl_suffix: &str) -> SqlResult<()> {
        if !self.has_column(table, column)? {
            let sql = format!("ALTER TABLE {table} ADD COLUMN {column} {ddl_suffix}");
            self.conn.execute(&sql, [])?;
        }
        Ok(())
    }

    fn migrate(&self) -> SqlResult<()> {
        self.conn.execute_batch(
            "
            PRAGMA foreign_keys = ON;

            CREATE TABLE IF NOT EXISTS profile (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                full_name TEXT NOT NULL DEFAULT '',
                display_name TEXT NOT NULL DEFAULT '',
                email TEXT NOT NULL DEFAULT '',
                phone TEXT NOT NULL DEFAULT '',
                birth_date TEXT NOT NULL DEFAULT '',
                location TEXT NOT NULL DEFAULT '',
                bio TEXT NOT NULL DEFAULT '',
                avatar_path TEXT NOT NULL DEFAULT '',
                compact_mode INTEGER NOT NULL DEFAULT 0,
                auto_lock INTEGER NOT NULL DEFAULT 1
            );

            INSERT OR IGNORE INTO profile (id) VALUES (1);

            CREATE TABLE IF NOT EXISTS contacts (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                email TEXT NOT NULL DEFAULT '',
                phone TEXT NOT NULL DEFAULT '',
                birthday TEXT NOT NULL DEFAULT '',
                note TEXT NOT NULL DEFAULT '',
                avatar_path TEXT NOT NULL DEFAULT ''
            );

            CREATE TABLE IF NOT EXISTS gifts (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                contact_name TEXT NOT NULL DEFAULT '',
                title TEXT NOT NULL,
                done INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS list_items (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                list_name TEXT NOT NULL DEFAULT 'General',
                text TEXT NOT NULL,
                done INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS app_settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            ",
        )?;

        self.ensure_column("contacts", "email", "TEXT NOT NULL DEFAULT ''")?;
        self.ensure_column("contacts", "phone", "TEXT NOT NULL DEFAULT ''")?;
        self.ensure_column("contacts", "birthday", "TEXT NOT NULL DEFAULT ''")?;
        self.ensure_column("contacts", "note", "TEXT NOT NULL DEFAULT ''")?;
        self.ensure_column("contacts", "avatar_path", "TEXT NOT NULL DEFAULT ''")?;

        Ok(())
    }

    pub fn load_profile(&self) -> SqlResult<ProfileRecord> {
        self.conn.query_row(
            "
            SELECT full_name, display_name, email, phone, birth_date, location, bio, avatar_path, compact_mode, auto_lock
            FROM profile WHERE id = 1
            ",
            [],
            |row| {
                Ok(ProfileRecord {
                    full_name: row.get(0)?,
                    display_name: row.get(1)?,
                    email: row.get(2)?,
                    phone: row.get(3)?,
                    birth_date: row.get(4)?,
                    location: row.get(5)?,
                    bio: row.get(6)?,
                    avatar_path: row.get(7)?,
                    compact_mode: row.get::<_, i64>(8)? != 0,
                    auto_lock: row.get::<_, i64>(9)? != 0,
                })
            },
        )
    }

    pub fn activity_summary(&self) -> SqlResult<ActivitySummary> {
        let contacts_count: i64 =
            self.conn
                .query_row("SELECT COUNT(*) FROM contacts", [], |r| r.get(0))?;
        let (gifts_total, gifts_done): (i64, i64) = self.conn.query_row(
            "SELECT COUNT(*), COALESCE(SUM(CASE WHEN done != 0 THEN 1 ELSE 0 END), 0) FROM gifts",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        let (lists_total, lists_done): (i64, i64) = self.conn.query_row(
            "SELECT COUNT(*), COALESCE(SUM(CASE WHEN done != 0 THEN 1 ELSE 0 END), 0) FROM list_items",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;

        Ok(ActivitySummary {
            contacts_count,
            gifts_total,
            gifts_done,
            lists_total,
            lists_done,
            db_path: Self::db_path().to_string_lossy().to_string(),
        })
    }

    pub fn save_profile(&self, p: &ProfileRecord) -> SqlResult<()> {
        self.conn.execute(
            "
            UPDATE profile SET
                full_name = ?1,
                display_name = ?2,
                email = ?3,
                phone = ?4,
                birth_date = ?5,
                location = ?6,
                bio = ?7,
                avatar_path = ?8,
                compact_mode = ?9,
                auto_lock = ?10
            WHERE id = 1
            ",
            params![
                p.full_name,
                p.display_name,
                p.email,
                p.phone,
                p.birth_date,
                p.location,
                p.bio,
                p.avatar_path,
                if p.compact_mode { 1 } else { 0 },
                if p.auto_lock { 1 } else { 0 },
            ],
        )?;
        Ok(())
    }

    pub fn load_contacts_full(&self) -> SqlResult<Vec<ContactRecord>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, email, phone, birthday, note, avatar_path FROM contacts ORDER BY id ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            let id: i64 = row.get(0)?;
            Ok(ContactRecord {
                id: id as i32,
                name: row.get(1)?,
                email: row.get(2)?,
                phone: row.get(3)?,
                birthday: row.get(4)?,
                note: row.get(5)?,
                avatar_path: row.get(6)?,
            })
        })?;
        rows.collect()
    }

    pub fn insert_contact_full(&self, c: &ContactRecord) -> SqlResult<i32> {
        self.conn.execute(
            "INSERT INTO contacts (name, email, phone, birthday, note, avatar_path)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![c.name, c.email, c.phone, c.birthday, c.note, c.avatar_path],
        )?;
        Ok(self.conn.last_insert_rowid() as i32)
    }

    pub fn update_contact_full(&self, c: &ContactRecord) -> SqlResult<()> {
        self.conn.execute(
            "UPDATE contacts
             SET name = ?1, email = ?2, phone = ?3, birthday = ?4, note = ?5, avatar_path = ?6
             WHERE id = ?7",
            params![
                c.name,
                c.email,
                c.phone,
                c.birthday,
                c.note,
                c.avatar_path,
                c.id
            ],
        )?;
        Ok(())
    }

    pub fn delete_contact(&self, id: i32) -> SqlResult<()> {
        self.conn
            .execute("DELETE FROM contacts WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn load_accounts(&self) -> SqlResult<(String, String, String)> {
        let github = self.get_setting("account_github")?.unwrap_or_default();
        let email = self.get_setting("account_email")?.unwrap_or_default();
        let sync = self
            .get_setting("account_sync")?
            .unwrap_or_else(|| "Local only".to_string());
        Ok((github, email, sync))
    }

    pub fn save_accounts(&self, github: &str, email: &str, sync: &str) -> SqlResult<()> {
        self.set_setting("account_github", github)?;
        self.set_setting("account_email", email)?;
        self.set_setting("account_sync", sync)?;
        Ok(())
    }

    pub fn snapshot_dir_path() -> PathBuf {
        Self::db_path()
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."))
    }

    pub fn load_gifts(&self) -> SqlResult<Vec<Gift>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, contact_name, title, done FROM gifts ORDER BY id ASC")?;
        let rows = stmt.query_map([], |row| {
            let id: i64 = row.get(0)?;
            let contact_name: String = row.get(1)?;
            let title: String = row.get(2)?;
            let done: i64 = row.get(3)?;
            Ok(Gift {
                id: id as i32,
                contact_name: contact_name.into(),
                title: title.into(),
                done: done != 0,
            })
        })?;
        rows.collect()
    }

    pub fn insert_gift(&self, contact_name: &str, title: &str) -> SqlResult<i32> {
        self.conn.execute(
            "INSERT INTO gifts (contact_name, title, done) VALUES (?1, ?2, 0)",
            params![contact_name, title],
        )?;
        Ok(self.conn.last_insert_rowid() as i32)
    }

    pub fn set_gift_done(&self, id: i32, done: bool) -> SqlResult<()> {
        self.conn.execute(
            "UPDATE gifts SET done = ?1 WHERE id = ?2",
            params![if done { 1 } else { 0 }, id],
        )?;
        Ok(())
    }

    pub fn load_list_items(&self) -> SqlResult<Vec<VaultListItem>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, list_name, text, done FROM list_items ORDER BY id ASC")?;
        let rows = stmt.query_map([], |row| {
            let id: i64 = row.get(0)?;
            let list_name: String = row.get(1)?;
            let text: String = row.get(2)?;
            let done: i64 = row.get(3)?;
            Ok(VaultListItem {
                id: id as i32,
                list_name: list_name.into(),
                text: text.into(),
                done: done != 0,
            })
        })?;
        rows.collect()
    }

    pub fn insert_list_item(&self, list_name: &str, text: &str) -> SqlResult<i32> {
        self.conn.execute(
            "INSERT INTO list_items (list_name, text, done) VALUES (?1, ?2, 0)",
            params![list_name, text],
        )?;
        Ok(self.conn.last_insert_rowid() as i32)
    }

    pub fn set_list_item_done(&self, id: i32, done: bool) -> SqlResult<()> {
        self.conn.execute(
            "UPDATE list_items SET done = ?1 WHERE id = ?2",
            params![if done { 1 } else { 0 }, id],
        )?;
        Ok(())
    }

    pub fn get_setting(&self, key: &str) -> SqlResult<Option<String>> {
        self.conn
            .query_row(
                "SELECT value FROM app_settings WHERE key = ?1",
                [key],
                |row| row.get(0),
            )
            .optional()
    }

    pub fn set_setting(&self, key: &str, value: &str) -> SqlResult<()> {
        self.conn.execute(
            "INSERT INTO app_settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }
}
