// ─────────────────────────────────────────────────────────────────────────────
// main.rs – Entry point aplikasi Rust Code Editor
//
// Struktur proyek:
//   src/
//     main.rs      ← entry point (file ini)
//     app.rs       ← CodeEditorApp: state & loop render egui
//     tab.rs       ← struct Tab (model data setiap tab)
//     db.rs        ← Database: operasi SQLite via rusqlite
//     highlight.rs ← Highlighter: syntax highlighting via syntect
//
// Database:
//   File `editor_drafts.db` dibuat otomatis di direktori kerja saat pertama kali
//   aplikasi dijalankan. Semua tab dan pengaturan disimpan di sini.
// ─────────────────────────────────────────────────────────────────────────────

// Deklarasi modul – Rust akan mencari src/<nama>.rs secara otomatis
mod app;
mod db;
mod highlight;
mod tab;

fn main() -> eframe::Result<()> {
    // Opsi jendela native
    let native_options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Rust Code Editor")
            .with_inner_size([1280.0, 800.0])   // ukuran awal jendela
            .with_min_inner_size([640.0, 400.0]) // ukuran minimum
            .with_decorations(false)             // clean tanpa title bar bawaan OS
            .with_icon(eframe::icon_data::from_png_bytes(&[]).unwrap_or_default()),
        ..Default::default()
    };

    // Jalankan event loop eframe
    // `run_native` memblokir hingga jendela ditutup
    eframe::run_native(
        "Rust Code Editor",                   // nama aplikasi (untuk title bar & taskbar)
        native_options,
        // Factory function: dipanggil sekali saat startup untuk membuat state aplikasi
        Box::new(|cc| Ok(Box::new(app::CodeEditorApp::new(cc)))),
    )
}
