// ─────────────────────────────────────────────────────────────────────────────
// app.rs – State utama aplikasi dan implementasi eframe::App
// ─────────────────────────────────────────────────────────────────────────────

use std::sync::Arc;

use eframe::egui::{self, Color32, FontFamily, FontId, RichText};

use crate::{db::Database, highlight::Highlighter, tab::Tab};

// ─────────────────────────────────────────────────────────────────────────────
// Tipe pembantu
// ─────────────────────────────────────────────────────────────────────────────

/// Dua pilihan font yang tersedia di editor
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FontType {
    Monospace,
    SansSerif,
}

impl FontType {
    /// Konversi ke `egui::FontFamily`
    pub fn family(self) -> FontFamily {
        match self {
            FontType::Monospace => FontFamily::Monospace,
            FontType::SansSerif => FontFamily::Proportional,
        }
    }

    /// Label teks untuk UI
    pub fn label(self) -> &'static str {
        match self {
            FontType::Monospace => "Monospace",
            FontType::SansSerif => "Sans-Serif",
        }
    }

    /// Serialisasi ke string untuk database
    pub fn to_str(self) -> &'static str {
        match self {
            FontType::Monospace => "Monospace",
            FontType::SansSerif => "SansSerif",
        }
    }

    /// Deserialisasi dari string yang tersimpan di database
    pub fn from_str(s: &str) -> Self {
        if s == "SansSerif" {
            FontType::SansSerif
        } else {
            FontType::Monospace
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Tipe pembantu tambahan
// ─────────────────────────────────────────────────────────────────────────────

/// Informasi font sistem yang terdeteksi
#[derive(Debug, Clone)]
pub struct SystemFontInfo {
    pub family: String,
    pub path: std::path::PathBuf,
}

// ─────────────────────────────────────────────────────────────────────────────
// State aplikasi utama
// ─────────────────────────────────────────────────────────────────────────────

pub struct CodeEditorApp {
    /// Semua tab yang sedang terbuka
    tabs: Vec<Tab>,

    /// Indeks tab yang sedang ditampilkan
    active_tab: usize,

    /// Koneksi database SQLite
    db: Database,

    /// Highlighter dibungkus Arc agar bisa di-clone murah ke closure layouter
    highlighter: Arc<Highlighter>,

    /// Ukuran font editor saat ini (dalam poin)
    font_size: f32,

    /// Jenis font editor saat ini
    font_type: FontType,

    /// True → tampilan gelap, False → tampilan terang
    dark_mode: bool,

    /// Apakah syntax highlighting aktif
    syntax_highlighting: bool,

    /// Counter untuk memberi nomor unik pada tab "Untitled N"
    untitled_counter: usize,

    /// Konten setiap tab saat terakhir disimpan ke SQLite.
    /// Digunakan untuk mendeteksi perubahan dan menghindari write DB yang tidak perlu.
    last_saved_contents: Vec<String>,

    /// Waktu terakhir auto-save dijalankan; digunakan sebagai debounce
    last_save_time: std::time::Instant,

    /// Menampilkan dialog pengaturan
    show_settings: bool,

    /// Query pencarian font sistem
    font_search_query: String,

    /// Cache font sistem yang terdaftar di komputer
    system_fonts: Vec<SystemFontInfo>,

    /// Channel receiver untuk pemindaian font sistem di background thread
    fonts_receiver: Option<std::sync::mpsc::Receiver<Vec<SystemFontInfo>>>,

    /// Penanda apakah pemindaian font sudah dimulai
    font_scan_started: bool,

    /// Nama font kustom yang dipilih (jika ada)
    custom_font_name: String,

    /// Path font kustom yang dipilih
    custom_font_path: String,

    /// Apakah menggunakan font kustom dari sistem
    use_custom_font: bool,
}

impl CodeEditorApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // ── Buka database ─────────────────────────────────────────────────────
        let db = Database::open("editor_drafts.db")
            .expect("Gagal membuka database SQLite");

        // ── Pulihkan pengaturan terakhir dari DB ──────────────────────────────
        let dark_mode = db
            .load_setting("dark_mode")
            .ok()
            .flatten()
            .map(|v| v == "true")
            .unwrap_or(true); // default: dark mode

        let font_size: f32 = db
            .load_setting("font_size")
            .ok()
            .flatten()
            .and_then(|v| v.parse().ok())
            .unwrap_or(15.0);

        let font_type = db
            .load_setting("font_type")
            .ok()
            .flatten()
            .map(|v| FontType::from_str(&v))
            .unwrap_or(FontType::Monospace);

        let syntax_highlighting = db
            .load_setting("syntax_highlighting")
            .ok()
            .flatten()
            .map(|v| v == "true")
            .unwrap_or(true);

        let use_custom_font = db
            .load_setting("use_custom_font")
            .ok()
            .flatten()
            .map(|v| v == "true")
            .unwrap_or(false);

        let custom_font_name = db
            .load_setting("custom_font_name")
            .ok()
            .flatten()
            .unwrap_or_default();

        let custom_font_path = db
            .load_setting("custom_font_path")
            .ok()
            .flatten()
            .unwrap_or_default();

        // ── Terapkan font kustom awal jika dikonfigurasi ────────────────────────
        if use_custom_font && !custom_font_path.is_empty() {
            Self::apply_custom_font(&cc.egui_ctx, &custom_font_name, &custom_font_path);
        }

        // ── Terapkan tema awal berdasarkan pengaturan yang dipulihkan ─────────
        if dark_mode {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
        } else {
            cc.egui_ctx.set_visuals(egui::Visuals::light());
        }

        // ── Muat tab dari database ────────────────────────────────────────────
        let mut tabs = db.load_tabs().unwrap_or_default();

        // Jika tidak ada tab tersimpan, buat satu tab kosong
        if tabs.is_empty() {
            tabs.push(Tab::new_untitled(0));
        }

        // Snapshot konten untuk deteksi perubahan
        let last_saved_contents: Vec<String> = tabs.iter().map(|t| t.content.clone()).collect();

        // Hitung berapa banyak tab "Untitled" yang sudah ada
        let untitled_counter = tabs
            .iter()
            .filter(|t| t.title.starts_with("Untitled"))
            .count();

        Self {
            last_saved_contents,
            tabs,
            active_tab: 0,
            db,
            highlighter: Arc::new(Highlighter::default()),
            font_size,
            font_type,
            dark_mode,
            syntax_highlighting,
            untitled_counter,
            last_save_time: std::time::Instant::now(),
            show_settings: false,
            font_search_query: String::new(),
            system_fonts: Vec::new(),
            fonts_receiver: None,
            font_scan_started: false,
            custom_font_name,
            custom_font_path,
            use_custom_font,
        }
    }

    // ─────────────────────────────────────────────────────────────────────────
    // Helper methods
    // ─────────────────────────────────────────────────────────────────────────

    /// Buat `FontId` editor berdasarkan pengaturan font saat ini
    fn editor_font_id(&self) -> FontId {
        let family = if self.use_custom_font && !self.custom_font_name.is_empty() {
            FontFamily::Name(self.custom_font_name.clone().into())
        } else {
            self.font_type.family()
        };
        FontId::new(self.font_size, family)
    }

    /// Tambahkan tab baru yang kosong dan aktifkan
    fn new_tab(&mut self) {
        self.untitled_counter += 1;
        let position = self.tabs.len() as i64;
        let mut tab = Tab::new_untitled(position);
        if self.untitled_counter > 1 {
            tab.title = format!("Untitled {}", self.untitled_counter);
        }
        self.tabs.push(tab);
        self.last_saved_contents.push(String::new());
        self.active_tab = self.tabs.len() - 1;
    }

    /// Tutup tab pada indeks tertentu dan hapus dari database
    fn close_tab(&mut self, index: usize) {
        if index < self.tabs.len() {
            let id = self.tabs[index].id;
            let _ = self.db.delete_tab(id);
            self.tabs.remove(index);
            self.last_saved_contents.remove(index);
        }
        // Jika semua tab ditutup, buat satu tab baru
        if self.tabs.is_empty() {
            self.untitled_counter += 1;
            self.tabs.push(Tab::new_untitled(0));
            self.last_saved_contents.push(String::new());
        }
        // Pastikan active_tab tidak out-of-bounds
        if self.active_tab >= self.tabs.len() {
            self.active_tab = self.tabs.len() - 1;
        }
    }

    /// Buka dialog file dan muat file yang dipilih ke dalam tab
    fn open_file(&mut self) {
        if let Some(path) = rfd::FileDialog::new().pick_file() {
            match std::fs::read_to_string(&path) {
                Ok(content) => {
                    let title = path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("Untitled")
                        .to_string();

                    // Gunakan tab aktif jika masih kosong dan belum punya file
                    let reuse_current = self
                        .tabs
                        .get(self.active_tab)
                        .map(|t| t.content.is_empty() && t.file_path.is_none())
                        .unwrap_or(false);

                    if reuse_current {
                        let tab = &mut self.tabs[self.active_tab];
                        tab.title = title;
                        tab.content = content.clone();
                        tab.file_path = Some(path);
                        tab.is_modified = false;
                        self.last_saved_contents[self.active_tab] = content;
                    } else {
                        // Buka di tab baru
                        let position = self.tabs.len() as i64;
                        let tab = Tab {
                            id: 0,
                            title,
                            content: content.clone(),
                            file_path: Some(path),
                            is_modified: false,
                            position,
                        };
                        self.tabs.push(tab);
                        self.last_saved_contents.push(content);
                        self.active_tab = self.tabs.len() - 1;
                    }
                }
                Err(e) => {
                    eprintln!("Gagal membaca file: {e}");
                }
            }
        }
    }

    /// Simpan tab aktif ke file yang sudah terkait, atau panggil save_file_as
    fn save_file(&mut self) {
        if self.tabs.is_empty() {
            return;
        }
        if self.tabs[self.active_tab].file_path.is_some() {
            let path = self.tabs[self.active_tab].file_path.clone().unwrap();
            let content = self.tabs[self.active_tab].content.clone();
            if std::fs::write(&path, content).is_ok() {
                self.tabs[self.active_tab].is_modified = false;
            }
        } else {
            self.save_file_as();
        }
    }

    /// Buka dialog "simpan sebagai" dan tulis konten ke path baru
    fn save_file_as(&mut self) {
        if self.tabs.is_empty() {
            return;
        }
        if let Some(path) = rfd::FileDialog::new().save_file() {
            let content = self.tabs[self.active_tab].content.clone();
            if std::fs::write(&path, content).is_ok() {
                let title = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("Untitled")
                    .to_string();
                let tab = &mut self.tabs[self.active_tab];
                tab.file_path = Some(path);
                tab.title = title;
                tab.is_modified = false;
            }
        }
    }

    /// Auto-save ke SQLite dengan debounce 2 detik.
    /// Hanya menulis ke DB jika konten benar-benar berubah.
    fn auto_save(&mut self) {
        // Debounce: jangan save lebih sering dari setiap 2 detik
        if self.last_save_time.elapsed() < std::time::Duration::from_secs(2) {
            return;
        }
        self.last_save_time = std::time::Instant::now();

        for i in 0..self.tabs.len() {
            let has_changed = self
                .last_saved_contents
                .get(i)
                .map(|prev| prev != &self.tabs[i].content)
                .unwrap_or(true); // belum pernah disave → anggap berubah

            if has_changed {
                if let Err(e) = self.db.save_tab(&mut self.tabs[i]) {
                    eprintln!("Auto-save gagal untuk tab {i}: {e}");
                } else {
                    // Sinkronkan snapshot
                    while self.last_saved_contents.len() <= i {
                        self.last_saved_contents.push(String::new());
                    }
                    self.last_saved_contents[i] = self.tabs[i].content.clone();
                }
            }
        }
    }

    /// Mulai memindai font sistem di background thread
    fn start_font_scan(&mut self) {
        if self.font_scan_started {
            return;
        }
        self.font_scan_started = true;
        let (tx, rx) = std::sync::mpsc::channel();
        self.fonts_receiver = Some(rx);

        std::thread::spawn(move || {
            let mut db = fontdb::Database::new();
            db.load_system_fonts();
            let mut fonts = Vec::new();
            for face in db.faces() {
                if let fontdb::Source::File(ref path) = face.source {
                    let family_name = face.families.first().map(|(name, _)| name.clone()).unwrap_or_else(|| "Unknown".to_string());
                    fonts.push(SystemFontInfo {
                        family: family_name,
                        path: path.clone(),
                    });
                }
            }
            // Urutkan dan hapus duplikasi berdasarkan nama keluarga (family)
            fonts.sort_by(|a, b| a.family.cmp(&b.family));
            fonts.dedup_by(|a, b| a.family == b.family);
            let _ = tx.send(fonts);
        });
    }

    /// Terapkan font kustom ke konteks egui
    fn apply_custom_font(ctx: &egui::Context, font_name: &str, font_path: &str) -> bool {
        if font_path.is_empty() {
            return false;
        }
        if let Ok(font_bytes) = std::fs::read(font_path) {
            let mut definitions = egui::FontDefinitions::default();
            // Masukkan font baru ke database egui
            definitions.font_data.insert(
                font_name.to_owned(),
                egui::FontData::from_owned(font_bytes),
            );
            // Daftarkan di bawah custom FontFamily Name agar bisa digunakan terpisah
            let family = egui::FontFamily::Name(font_name.to_owned().into());
            definitions.families.insert(family, vec![font_name.to_owned()]);
            ctx.set_fonts(definitions);
            true
        } else {
            false
        }
    }

    /// Render dialog pengaturan
    fn render_settings_ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.vertical(|ui| {
            ui.heading("⚙ Pengaturan Editor");
            ui.add_space(8.0);

            // ── Pemilihan Ukuran Font ──────────────────────────────────────────
            ui.label(RichText::new("Ukuran Font").strong());
            ui.horizontal(|ui| {
                let prev_size = self.font_size;
                ui.add(
                    egui::Slider::new(&mut self.font_size, 10.0_f32..=36.0)
                        .suffix(" pt")
                        .fixed_decimals(0),
                );
                if (prev_size - self.font_size).abs() > f32::EPSILON {
                    let _ = self
                        .db
                        .save_setting("font_size", &self.font_size.to_string());
                }
                if ui.button("Reset").clicked() {
                    self.font_size = 15.0;
                    let _ = self.db.save_setting("font_size", "15.0");
                }
            });

            ui.add_space(12.0);

            // ── Pemilihan Sumber Font ──────────────────────────────────────────
            ui.label(RichText::new("Sumber Font").strong());
            ui.horizontal(|ui| {
                let prev_use_custom = self.use_custom_font;
                ui.radio_value(&mut self.use_custom_font, false, "Font Bawaan");
                ui.radio_value(&mut self.use_custom_font, true, "Font Sistem");

                if prev_use_custom != self.use_custom_font {
                    let _ = self.db.save_setting(
                        "use_custom_font",
                        if self.use_custom_font { "true" } else { "false" },
                    );
                    
                    // Jika beralih ke bawaan, kita reset font definitions
                    if !self.use_custom_font {
                        ctx.set_fonts(egui::FontDefinitions::default());
                    } else if !self.custom_font_path.is_empty() {
                        // Jika beralih ke kustom, terapkan kembali font kustom yang dipilih
                        Self::apply_custom_font(ctx, &self.custom_font_name, &self.custom_font_path);
                    }
                }
            });

            ui.add_space(8.0);

            if !self.use_custom_font {
                // ── Font Bawaan: Monospace vs Sans-Serif ───────────────────────
                ui.label("Pilih Font Bawaan:");
                let prev_font = self.font_type;
                egui::ComboBox::from_id_salt("settings_font_type_selector")
                    .selected_text(self.font_type.label())
                    .width(180.0)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut self.font_type,
                            FontType::Monospace,
                            "Monospace",
                        );
                        ui.selectable_value(
                            &mut self.font_type,
                            FontType::SansSerif,
                            "Sans-Serif",
                        );
                    });
                if prev_font != self.font_type {
                    let _ = self
                        .db
                        .save_setting("font_type", self.font_type.to_str());
                }
            } else {
                // ── Font Sistem ──────────────────────────────────────────────
                // Mulai scan jika belum dimulai
                self.start_font_scan();

                if self.fonts_receiver.is_some() && self.system_fonts.is_empty() {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label("Memindai font sistem...");
                    });
                } else {
                    if !self.custom_font_name.is_empty() {
                        ui.label(RichText::new(format!("Font aktif: {}", self.custom_font_name)).color(Color32::from_rgb(100, 200, 100)));
                    } else {
                        ui.label(RichText::new("Pilih font dari daftar di bawah:").color(Color32::GRAY));
                    }
                    
                    ui.add_space(4.0);

                    // Kolom input pencarian font
                    ui.horizontal(|ui| {
                        ui.label("🔍 Cari:");
                        ui.text_edit_singleline(&mut self.font_search_query);
                        if ui.button("❌").on_hover_text("Hapus pencarian").clicked() {
                            self.font_search_query.clear();
                        }
                    });

                    ui.add_space(4.0);

                    // Daftar font scrollable
                    let filter = self.font_search_query.to_lowercase();
                    let filtered_fonts: Vec<&SystemFontInfo> = self
                        .system_fonts
                        .iter()
                        .filter(|f| f.family.to_lowercase().contains(&filter))
                        .collect();

                    egui::ScrollArea::vertical()
                        .max_height(200.0)
                        .id_salt("settings_fonts_scroll")
                        .show(ui, |ui| {
                            if filtered_fonts.is_empty() {
                                ui.label("Tidak ada font yang cocok.");
                            } else {
                                for font in filtered_fonts {
                                    let is_selected = self.custom_font_name == font.family;
                                    let label_text = &font.family;
                                    let response = ui.selectable_label(is_selected, label_text);
                                    if response.clicked() {
                                        let path_str = font.path.to_string_lossy().to_string();
                                        if Self::apply_custom_font(ctx, &font.family, &path_str) {
                                            self.custom_font_name = font.family.clone();
                                            self.custom_font_path = path_str.clone();
                                            let _ = self.db.save_setting("custom_font_name", &font.family);
                                            let _ = self.db.save_setting("custom_font_path", &path_str);
                                        }
                                    }
                                }
                            }
                        });
                }
            }

            ui.add_space(16.0);
            ui.separator();
            ui.add_space(4.0);

            // Tombol Tutup di bawah
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Tutup").clicked() {
                    self.show_settings = false;
                }
            });
        });
    }

    // ─────────────────────────────────────────────────────────────────────────
    // Render sections
    // ─────────────────────────────────────────────────────────────────────────

    /// Custom header bar yang menggabungkan menu, tab, drag handle, dan kontrol jendela
    fn render_custom_header(&mut self, ctx: &egui::Context) {
        let frame = egui::Frame::none()
            .fill(if self.dark_mode {
                Color32::from_rgb(30, 32, 40)
            } else {
                Color32::from_rgb(240, 242, 248)
            })
            .inner_margin(egui::Margin::symmetric(8.0, 4.0));

        egui::TopBottomPanel::top("custom_header")
            .frame(frame)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    // 1. Tombol kontrol jendela di sebelah kanan (di-render terlebih dahulu dalam layout RTL)
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;

                        // Helper closure to render circular window control buttons
                        let draw_win_btn = |ui: &mut egui::Ui, symbol: &str, is_close: bool, action: egui::ViewportCommand, tooltip: &str| {
                            let (rect, response) = ui.allocate_at_least(egui::vec2(24.0, 24.0), egui::Sense::click());
                            let is_hovered = response.hovered();
                            
                            // Background color
                            let bg_color = if is_close {
                                if is_hovered {
                                    Color32::from_rgb(230, 80, 80) // Red hover for close button
                                } else {
                                    Color32::TRANSPARENT
                                }
                            } else {
                                if is_hovered {
                                    if self.dark_mode {
                                        Color32::from_rgb(60, 62, 70) // Dark theme hover
                                    } else {
                                        Color32::from_rgb(210, 212, 218) // Light theme hover
                                    }
                                } else {
                                    Color32::TRANSPARENT
                                }
                            };
                            
                            // Symbol color
                            let symbol_color = if is_close {
                                if is_hovered {
                                    Color32::WHITE
                                } else {
                                    Color32::from_rgb(250, 100, 100)
                                }
                            } else {
                                if self.dark_mode {
                                    Color32::from_rgb(220, 222, 228)
                                } else {
                                    Color32::from_rgb(60, 62, 70)
                                }
                            };
                            
                            // Paint circular background
                            if bg_color != Color32::TRANSPARENT {
                                ui.painter().rect_filled(rect, egui::Rounding::same(12.0), bg_color);
                            }
                            
                            // Paint centered symbol
                            let font_id = egui::FontId::new(10.0, egui::FontFamily::Proportional);
                            ui.painter().text(
                                rect.center(),
                                egui::Align2::CENTER_CENTER,
                                symbol,
                                font_id,
                                symbol_color,
                            );
                            
                            let response = if !tooltip.is_empty() {
                                response.on_hover_text(tooltip)
                            } else {
                                response
                            };
                            
                            if response.clicked() {
                                ui.ctx().send_viewport_cmd(action);
                            }
                        };

                        // Tombol Tutup (✕) - rendered first, so far right in RTL layout
                        draw_win_btn(ui, "✕", true, egui::ViewportCommand::Close, "Tutup");

                        // Tombol Maksimal/Restore (❐ / ☐)
                        let is_maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                        let max_symbol = if is_maximized { "❐" } else { "☐" };
                        draw_win_btn(ui, max_symbol, false, egui::ViewportCommand::Maximized(!is_maximized), "Maksimal");

                        // Tombol Minimal (⎯)
                        draw_win_btn(ui, "⎯", false, egui::ViewportCommand::Minimized(true), "Minimal");

                        // 2. Elemen rata kiri (menu dan tab)
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            ui.label(RichText::new("📝").size(14.0));

                            // Menu Utama (Gabungan File, View, & Settings)
                            ui.menu_button("Menu ☰", |ui| {
                                ui.set_min_width(200.0);
                                
                                ui.label(RichText::new("📁 File").strong());
                                if ui.button("🆕  New Tab         Ctrl+T").clicked() {
                                    self.new_tab();
                                    ui.close_menu();
                                }
                                if ui.button("📂  Open File…      Ctrl+O").clicked() {
                                    self.open_file();
                                    ui.close_menu();
                                }
                                if ui.button("💾  Save            Ctrl+S").clicked() {
                                    self.save_file();
                                    ui.close_menu();
                                }
                                if ui.button("💾  Save As…   Ctrl+Shift+S").clicked() {
                                    self.save_file_as();
                                    ui.close_menu();
                                }
                                
                                ui.separator();
                                
                                ui.label(RichText::new("👁 View").strong());
                                let mode_label = if self.dark_mode { "☀  Light Mode" } else { "🌙  Dark Mode" };
                                if ui.button(mode_label).clicked() {
                                    self.dark_mode = !self.dark_mode;
                                    ctx.set_visuals(if self.dark_mode {
                                        egui::Visuals::dark()
                                    } else {
                                        egui::Visuals::light()
                                    });
                                    let _ = self.db.save_setting(
                                        "dark_mode",
                                        if self.dark_mode { "true" } else { "false" },
                                    );
                                    ui.close_menu();
                                }
                                
                                let hl_label = if self.syntax_highlighting {
                                    "⊘  Disable Highlighting"
                                } else {
                                    "✦  Enable Highlighting"
                                };
                                if ui.button(hl_label).clicked() {
                                    self.syntax_highlighting = !self.syntax_highlighting;
                                    let _ = self.db.save_setting(
                                        "syntax_highlighting",
                                        if self.syntax_highlighting { "true" } else { "false" },
                                    );
                                    ui.close_menu();
                                }
                                
                                ui.separator();
                                
                                ui.label(RichText::new("⚙ Settings").strong());
                                if ui.button("🔧  Preferences…").clicked() {
                                    self.show_settings = true;
                                    ui.close_menu();
                                }
                                
                                ui.separator();
                                if ui.button("🚪  Exit").clicked() {
                                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                                }
                            });

                            ui.separator();

                            // Area Tab (Scrollable secara horizontal)
                            egui::ScrollArea::horizontal()
                                .id_salt("tabs_scroll_area")
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 2.0;
                                        let mut close_index: Option<usize> = None;

                                        for i in 0..self.tabs.len() {
                                            let is_active = i == self.active_tab;
                                            let title = self.tabs[i].display_title();

                                            let (bg, fg) = if is_active {
                                                if self.dark_mode {
                                                    (Color32::from_rgb(50, 90, 140), Color32::WHITE)
                                                } else {
                                                    (Color32::from_rgb(195, 220, 255), Color32::from_rgb(10, 10, 10))
                                                }
                                            } else if self.dark_mode {
                                                (Color32::from_rgb(45, 48, 55), Color32::from_rgb(180, 180, 180))
                                            } else {
                                                (Color32::from_rgb(220, 222, 228), Color32::from_rgb(60, 60, 60))
                                            };

                                            ui.horizontal(|ui| {
                                                ui.spacing_mut().item_spacing.x = 0.0;

                                                let tab_btn = egui::Button::new(RichText::new(&title).color(fg))
                                                    .fill(bg)
                                                    .min_size(egui::vec2(80.0, 22.0));

                                                if ui.add(tab_btn).clicked() {
                                                    self.active_tab = i;
                                                }

                                                let close_btn = egui::Button::new(
                                                    RichText::new("×")
                                                        .color(Color32::from_rgb(180, 100, 100))
                                                        .size(13.0),
                                                )
                                                .fill(bg)
                                                .min_size(egui::vec2(16.0, 22.0));

                                                if ui.add(close_btn).clicked() {
                                                    close_index = Some(i);
                                                }
                                            });
                                        }

                                        // Tombol tambah tab baru (+)
                                        let add_btn = egui::Button::new(
                                            RichText::new(" + ")
                                                .color(Color32::from_rgb(100, 200, 100))
                                                .strong()
                                        )
                                        .frame(false);
                                        
                                        if ui.add(add_btn).on_hover_text("Tambah tab baru").clicked() {
                                            self.new_tab();
                                        }

                                        if let Some(idx) = close_index {
                                            self.close_tab(idx);
                                        }
                                    });
                                });

                            // Drag Handle di ruang kosong yang tersisa di tengah
                            let drag_rect = ui.available_rect_before_wrap();
                            let drag_response = ui.interact(
                                drag_rect,
                                ui.make_persistent_id("title_bar_drag_middle"),
                                egui::Sense::drag(),
                            );
                            if drag_response.drag_started_by(egui::PointerButton::Primary) {
                                ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
                            }
                        });
                    });
                });
            });
    }

    /// Status bar bawah: informasi baris, karakter, path file, dan status auto-save
    fn render_status_bar(&self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if let Some(tab) = self.tabs.get(self.active_tab) {
                    let lines = tab.content.lines().count();
                    let chars = tab.content.chars().count();

                    ui.label(
                        RichText::new(format!("Baris: {lines}  |  Karakter: {chars}"))
                            .small()
                            .color(Color32::GRAY),
                    );

                    ui.separator();
                    ui.label(
                        RichText::new("● auto-save aktif")
                            .small()
                            .color(Color32::from_rgb(100, 200, 100)),
                    );

                    if tab.is_modified {
                        ui.separator();
                        ui.label(
                            RichText::new("● Belum disimpan ke file")
                                .small()
                                .color(Color32::from_rgb(255, 160, 40)),
                        );
                    }

                    // Tampilkan path file (jika ada) rata kanan
                    if let Some(path) = &tab.file_path {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new(path.to_string_lossy().as_ref())
                                    .small()
                                    .color(Color32::GRAY),
                            );
                        });
                    }

                    // Tampilkan mode highlighting di ujung kanan
                    let hl_text = if self.syntax_highlighting {
                        format!("✦ {}", tab.file_extension().to_uppercase())
                    } else {
                        "plain text".to_string()
                    };
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(hl_text)
                                .small()
                                .color(Color32::from_rgb(120, 180, 255)),
                        );
                    });
                }
            });
        });
    }

    /// Area editor utama dengan syntax highlighting dan custom font
    fn render_editor(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            if self.tabs.is_empty() {
                ui.centered_and_justified(|ui| {
                    ui.label(RichText::new("Tidak ada tab terbuka").color(Color32::GRAY));
                });
                return;
            }

            // ── Pre-clone nilai yang dibutuhkan sebelum borrow mutable ────────
            // Ini menghindari konflik borrow antara closure layouter dan
            // mutable borrow pada self.tabs[active_tab].content
            let font_id = self.editor_font_id();
            let dark_mode = self.dark_mode;
            let syntax_highlighting = self.syntax_highlighting;
            let highlighter = Arc::clone(&self.highlighter); // clone Arc (murah)
            let active_tab = self.active_tab;
            let extension = self.tabs[active_tab].file_extension();

            // ── Scroll area dengan editor di dalamnya ─────────────────────────
            egui::ScrollArea::both()
                .id_salt("editor_scroll_area")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    // Pinjam mutable ke konten tab (borrow dilepas setelah blok ini)
                    let tab_content = &mut self.tabs[active_tab].content;

                    let response = if syntax_highlighting {
                        // ── Mode dengan syntax highlighting ───────────────
                        // Closure ini di-capture oleh `layouter` yang kemudian
                        // diteruskan ke TextEdit. Semua variabel yang di-capture
                        // sudah di-clone/copy sebelumnya sehingga tidak ada
                        // konflik dengan borrow mutable tab_content.
                        let mut layouter = |ui: &egui::Ui, text: &str, wrap_width: f32| {
                            let mut job =
                                highlighter.highlight(text, &extension, dark_mode, font_id.clone());
                            job.wrap.max_width = wrap_width;
                            ui.fonts(|f| f.layout_job(job))
                        };

                        egui::TextEdit::multiline(tab_content)
                            .code_editor()          // aktifkan fitur editor kode (tab, dll.)
                            .desired_rows(40)
                            .desired_width(f32::INFINITY)
                            .layouter(&mut layouter) // injeksi custom layouter berwarna
                            .show(ui)
                    } else {
                        // ── Mode plain text tanpa highlighting ────────────
                        let mut layouter = |ui: &egui::Ui, text: &str, wrap_width: f32| {
                            let color = if dark_mode {
                                Color32::from_rgb(212, 212, 212)
                            } else {
                                Color32::from_rgb(30, 30, 30)
                            };
                            let job = egui::text::LayoutJob::simple(
                                text.to_owned(),
                                font_id.clone(),
                                color,
                                wrap_width,
                            );
                            ui.fonts(|f| f.layout_job(job))
                        };

                        egui::TextEdit::multiline(tab_content)
                            .code_editor()
                            .desired_rows(40)
                            .desired_width(f32::INFINITY)
                            .layouter(&mut layouter)
                            .show(ui)
                    };

                    // Tandai tab sebagai "modified" jika konten berubah
                    // dan tab sudah terkait dengan file di disk
                    if response.response.changed()
                        && self.tabs[active_tab].file_path.is_some()
                    {
                        self.tabs[active_tab].is_modified = true;
                    }
                });
        });
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Implementasi eframe::App
// ─────────────────────────────────────────────────────────────────────────────

impl eframe::App for CodeEditorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // ── Shortcut keyboard global ──────────────────────────────────────────
        ctx.input_mut(|input| {
            // Ctrl+T → Tab baru
            if input.consume_key(egui::Modifiers::CTRL, egui::Key::T) {
                self.new_tab();
            }
            // Ctrl+O → Buka file
            if input.consume_key(egui::Modifiers::CTRL, egui::Key::O) {
                self.open_file();
            }
            // Ctrl+S → Simpan
            if input.consume_key(egui::Modifiers::CTRL, egui::Key::S) {
                self.save_file();
            }
            // Ctrl+Shift+S → Simpan sebagai
            if input.consume_key(
                egui::Modifiers::CTRL | egui::Modifiers::SHIFT,
                egui::Key::S,
            ) {
                self.save_file_as();
            }
            // Ctrl+W → Tutup tab aktif
            if input.consume_key(egui::Modifiers::CTRL, egui::Key::W) {
                let idx = self.active_tab;
                self.close_tab(idx);
            }
        });

        // ── Periksa status pemindaian font sistem ─────────────────────────────
        if let Some(ref rx) = self.fonts_receiver {
            if let Ok(fonts) = rx.try_recv() {
                self.system_fonts = fonts;
                self.fonts_receiver = None;
            } else {
                // Minta repaint berkala selama pemindaian agar animasi spinner berjalan
                ctx.request_repaint();
            }
        }

        // ── Render semua panel (urutan penting di egui: top → bottom → central)
        self.render_custom_header(ctx);
        self.render_status_bar(ctx);   // bottom panel harus sebelum central panel
        self.render_editor(ctx);       // central panel harus paling akhir

        // ── Render dialog pengaturan ─────────────────────────────────────────
        if self.show_settings {
            let mut open = self.show_settings;
            egui::Window::new("Settings")
                .open(&mut open)
                .resizable(false)
                .collapsible(false)
                .show(ctx, |ui| {
                    self.render_settings_ui(ui, ctx);
                });
            self.show_settings = open;
        }

        // ── Auto-save ke SQLite (debounced setiap ~2 detik) ──────────────────
        self.auto_save();

        // Jadwalkan repaint berikutnya agar auto-save tetap berjalan
        // bahkan saat tidak ada input dari pengguna
        ctx.request_repaint_after(std::time::Duration::from_secs(2));
    }
}
