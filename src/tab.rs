// ─────────────────────────────────────────────────────────────────────────────
// tab.rs – Data model untuk satu tab editor
// ─────────────────────────────────────────────────────────────────────────────

use std::path::PathBuf;

/// Merepresentasikan satu tab di editor.
/// Setiap tab menyimpan konten teks, judul, dan path file opsional.
#[derive(Debug, Clone)]
pub struct Tab {
    /// ID dari database SQLite (0 = belum pernah disimpan ke DB)
    pub id: i64,

    /// Judul yang ditampilkan di tab bar (nama file atau "Untitled N")
    pub title: String,

    /// Konten teks yang ada di dalam area editor tab ini
    pub content: String,

    /// Path file di disk jika tab ini berasosiasi dengan file nyata
    pub file_path: Option<PathBuf>,

    /// True ketika konten di memori berbeda dengan file di disk.
    /// Auto-save ke SQLite tidak mempengaruhi flag ini – hanya operasi
    /// File → Save yang me-reset flag ini.
    pub is_modified: bool,

    /// Urutan posisi tab; digunakan untuk menyimpan urutan ke database
    pub position: i64,
}

impl Tab {
    /// Buat tab kosong baru tanpa asosiasi file
    pub fn new_untitled(position: i64) -> Self {
        Self {
            id: 0,
            title: "Untitled".to_string(),
            content: String::new(),
            file_path: None,
            is_modified: false,
            position,
        }
    }

    /// Judul yang dirender di UI.
    /// Menambahkan tanda "●" di depan jika ada perubahan yang belum di-save ke disk.
    pub fn display_title(&self) -> String {
        if self.is_modified {
            format!("● {}", self.title)
        } else {
            self.title.clone()
        }
    }

    /// Ekstensi file untuk syntax highlighting (default: "rs" jika tidak ada file)
    pub fn file_extension(&self) -> String {
        self.file_path
            .as_ref()
            .and_then(|p| p.extension())
            .and_then(|e| e.to_str())
            .unwrap_or("rs")
            .to_string()
    }
}
