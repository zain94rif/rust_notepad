// ─────────────────────────────────────────────────────────────────────────────
// db.rs – Lapisan database SQLite menggunakan rusqlite
// ─────────────────────────────────────────────────────────────────────────────

use rusqlite::{params, Connection, Result};

use crate::tab::Tab;

/// Membungkus koneksi SQLite dan menyediakan operasi tingkat tinggi untuk editor.
pub struct Database {
    conn: Connection,
}

impl Database {
    /// Buka (atau buat) database di path yang diberikan, lalu jalankan migrasi skema.
    pub fn open(path: &str) -> Result<Self> {
        let conn = Connection::open(path)?;
        let db = Self { conn };
        db.initialize()?;
        Ok(db)
    }

    /// Buat tabel jika belum ada (migrasi sederhana versi pertama).
    fn initialize(&self) -> Result<()> {
        self.conn.execute_batch(
            "
            -- Menyimpan semua tab yang sedang terbuka beserta kontennya
            CREATE TABLE IF NOT EXISTS tabs (
                id        INTEGER PRIMARY KEY AUTOINCREMENT,
                title     TEXT    NOT NULL DEFAULT 'Untitled',
                content   TEXT    NOT NULL DEFAULT '',
                file_path TEXT,                       -- NULL jika belum disimpan ke file
                position  INTEGER NOT NULL DEFAULT 0  -- urutan tab di tab bar
            );

            -- Pengaturan aplikasi (key-value store sederhana)
            CREATE TABLE IF NOT EXISTS settings (
                key   TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            ",
        )?;
        Ok(())
    }

    // ── Operasi Tab ──────────────────────────────────────────────────────────

    /// Muat semua tab dari database, diurutkan berdasarkan posisi.
    pub fn load_tabs(&self) -> Result<Vec<Tab>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, title, content, file_path, position
             FROM   tabs
             ORDER  BY position ASC",
        )?;

        let tabs = stmt
            .query_map([], |row| {
                Ok(Tab {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    content: row.get(2)?,
                    // Konversi string path menjadi PathBuf (NULL → None)
                    file_path: row
                        .get::<_, Option<String>>(3)?
                        .map(std::path::PathBuf::from),
                    is_modified: false,
                    position: row.get(4)?,
                })
            })?
            .filter_map(|r| r.ok())
            .collect();

        Ok(tabs)
    }

    /// Simpan satu tab: INSERT jika baru (id == 0), UPDATE jika sudah ada.
    /// Field `tab.id` diperbarui dengan ID yang dihasilkan database setelah INSERT.
    pub fn save_tab(&self, tab: &mut Tab) -> Result<()> {
        // Konversi PathBuf opsional ke String opsional untuk SQLite
        let path_str = tab
            .file_path
            .as_ref()
            .map(|p| p.to_string_lossy().to_string());

        if tab.id == 0 {
            // Tab baru – INSERT dan tangkap ID yang dihasilkan
            self.conn.execute(
                "INSERT INTO tabs (title, content, file_path, position)
                 VALUES (?1, ?2, ?3, ?4)",
                params![tab.title, tab.content, path_str, tab.position],
            )?;
            tab.id = self.conn.last_insert_rowid();
        } else {
            // Tab yang sudah ada – UPDATE
            self.conn.execute(
                "UPDATE tabs
                 SET    title=?1, content=?2, file_path=?3, position=?4
                 WHERE  id=?5",
                params![tab.title, tab.content, path_str, tab.position, tab.id],
            )?;
        }

        Ok(())
    }

    /// Hapus satu tab dari database berdasarkan ID-nya.
    pub fn delete_tab(&self, id: i64) -> Result<()> {
        if id > 0 {
            self.conn
                .execute("DELETE FROM tabs WHERE id=?1", params![id])?;
        }
        Ok(())
    }

    // ── Operasi Settings ─────────────────────────────────────────────────────

    /// Simpan pengaturan dengan INSERT OR REPLACE (upsert).
    pub fn save_setting(&self, key: &str, value: &str) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
            params![key, value],
        )?;
        Ok(())
    }

    /// Baca nilai pengaturan; mengembalikan None jika key tidak ditemukan.
    pub fn load_setting(&self, key: &str) -> Result<Option<String>> {
        match self.conn.query_row(
            "SELECT value FROM settings WHERE key=?1",
            params![key],
            |row| row.get(0),
        ) {
            Ok(val) => Ok(Some(val)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e),
        }
    }
}
