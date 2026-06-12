// ─────────────────────────────────────────────────────────────────────────────
// highlight.rs – Syntax highlighting menggunakan crate `syntect`
// ─────────────────────────────────────────────────────────────────────────────
//
// Cara kerja:
//   1. `syntect` mem-parse kode menjadi token berwarna sesuai definisi bahasa.
//   2. Setiap token dikonversi menjadi satu `TextFormat` (font + warna) dalam
//      sebuah `egui::text::LayoutJob`.
//   3. `LayoutJob` diteruskan ke `TextEdit::layouter` sehingga egui merender
//      teks dengan warna sintaks yang tepat sambil tetap bisa diedit.

use egui::{
    text::{LayoutJob, TextFormat},
    Color32, FontId,
};
use syntect::{
    easy::HighlightLines,
    highlighting::{Style, ThemeSet},
    parsing::SyntaxSet,
    util::LinesWithEndings,
};

/// Menyimpan SyntaxSet dan ThemeSet yang mahal untuk dibuat.
/// Dibungkus dalam `Arc` di `CodeEditorApp` agar bisa di-clone murah ke closure.
pub struct Highlighter {
    pub syntax_set: SyntaxSet,
    pub theme_set: ThemeSet,
}

impl Default for Highlighter {
    fn default() -> Self {
        Self {
            // Muat semua definisi bahasa bawaan syntect
            syntax_set: SyntaxSet::load_defaults_newlines(),
            // Muat semua tema warna bawaan syntect
            theme_set: ThemeSet::load_defaults(),
        }
    }
}

impl Highlighter {
    /// Buat `LayoutJob` berwarna untuk `code` berdasarkan ekstensi file dan mode tema.
    ///
    /// * `extension` – ekstensi tanpa titik, mis. `"rs"`, `"toml"`, `"json"`.
    /// * `dark_mode`  – memilih tema gelap atau terang dari syntect.
    /// * `font_id`    – font yang digunakan untuk semua token.
    pub fn highlight(&self, code: &str, extension: &str, dark_mode: bool, font_id: FontId) -> LayoutJob {
        let mut job = LayoutJob::default();

        // Temukan definisi sintaks berdasarkan ekstensi; fallback ke plain text
        let syntax = self
            .syntax_set
            .find_syntax_by_extension(extension)
            .unwrap_or_else(|| self.syntax_set.find_syntax_plain_text());

        // Pilih tema yang sesuai dengan mode UI saat ini
        // "base16-ocean.dark" → tema gelap bawaan syntect yang bagus
        // "InspiredGitHub"    → tema terang yang mirip GitHub
        let theme_name = if dark_mode {
            "base16-ocean.dark"
        } else {
            "InspiredGitHub"
        };
        let theme = &self.theme_set.themes[theme_name];

        // Warna fallback jika parsing gagal untuk satu baris
        let fallback_color = if dark_mode {
            Color32::from_rgb(192, 197, 206) // abu-abu terang untuk dark mode
        } else {
            Color32::from_rgb(36, 41, 46)    // hampir hitam untuk light mode
        };

        let mut hl = HighlightLines::new(syntax, theme);

        // Iterasi baris per baris (LinesWithEndings mempertahankan '\n')
        for line in LinesWithEndings::from(code) {
            match hl.highlight_line(line, &self.syntax_set) {
                Ok(ranges) => {
                    // Tambahkan setiap span token ke LayoutJob
                    for (style, text) in ranges {
                        job.append(
                            text,
                            0.0,
                            TextFormat {
                                font_id: font_id.clone(),
                                color: syntect_to_egui_color(style),
                                ..Default::default()
                            },
                        );
                    }
                }
                Err(_) => {
                    // Fallback: tampilkan baris tanpa warna jika parsing gagal
                    job.append(
                        line,
                        0.0,
                        TextFormat {
                            font_id: font_id.clone(),
                            color: fallback_color,
                            ..Default::default()
                        },
                    );
                }
            }
        }

        // Pastikan selalu ada minimal satu section agar egui tidak panic
        // pada teks kosong
        if job.sections.is_empty() {
            job.append(
                code,
                0.0,
                TextFormat {
                    font_id,
                    color: fallback_color,
                    ..Default::default()
                },
            );
        }

        job
    }
}

/// Konversi warna foreground dari `syntect::Style` ke `egui::Color32`.
fn syntect_to_egui_color(style: Style) -> Color32 {
    let c = style.foreground;
    Color32::from_rgba_premultiplied(c.r, c.g, c.b, c.a)
}
