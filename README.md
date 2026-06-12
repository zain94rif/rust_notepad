# Rust Notepad

A modern, simple, and clean tabbed text editor/notepad written in Rust using the **egui** (eframe) GUI framework and **SQLite** (rusqlite) for auto-saving drafts. Designed to look clean and premium, drawing inspiration from Windows 11 Notepad.

Aplikasi editor teks/notepad berbasis tab yang modern, sederhana, dan bersih yang ditulis dalam Rust menggunakan framework GUI **egui** (eframe) dan **SQLite** (rusqlite) untuk menyimpan draf secara otomatis. Didesain agar terlihat bersih dan premium, terinspirasi dari Notepad Windows 11.

---

## Table of Contents / Daftar Isi
1. [English Version](#english-version)
   - [Features](#features)
   - [How to Run](#how-to-run)
   - [Binary Size Optimization](#binary-size-optimization)
   - [Future Design & UI Improvements](#future-design--ui-improvements)
2. [Versi Bahasa Indonesia](#versi-bahasa-indonesia)
   - [Fitur Utama](#fitur-utama)
   - [Cara Menjalankan](#cara-menjalankan)
   - [Optimasi Ukuran Bineri](#optimasi-ukuran-bineri)
   - [Rencana Peningkatan Desain & UI](#rencana-peningkatan-desain--ui)

---

## English Version

### Features
* **Consolidated Menu**: A single modern "Menu ☰" dropdown containing File, View, and Preferences configurations, keeping the header bar clean.
* **Modern Circular Window Controls**: Custom-painted macOS/Windows-hybrid circular window buttons (Minimize, Maximize, and Close) with smooth hover transitions.
* **Stable Window Dragging**: Custom borderless dragging mechanism that integrates smoothly with OS window managers.
* **Multi-Tab Support**: Open multiple files or drafts in scrollable, closeable tabs.
* **SQLite Auto-Save**: Background debounce auto-saving to local SQLite database so you never lose your drafts.
* **Syntax Highlighting**: On/off togglable syntax highlighting using the pure-Rust `syntect` package.
* **System Font Customization**: Scan and apply any custom system font directly in the preferences.

### How to Run
Prerequisites: Make sure you have [Rust & Cargo](https://rustup.rs/) installed.

1. Clone or navigate to the repository directory.
2. Build and run in development mode:
   ```bash
   cargo run
   ```
3. Build for production (standard release):
   ```bash
   cargo build --release
   ```
   The compiled binary will be located at `target/release/rust_notepad`.

---

### Binary Size Optimization
By default, Rust compilation generates binaries optimized for compilation speed and debugging, which makes them quite large. To reduce the binary size (from ~40MB down to ~3MB-5MB), add these configurations to your [Cargo.toml](file:///home/arief/Workings/Github/rust_notepad/Cargo.toml):

1. **Configure Release Profile**:
   Add this at the bottom of your `Cargo.toml`:
   ```toml
   [profile.release]
   opt-level = "z"      # Optimize for size
   lto = true           # Enable Link-Time Optimization (LTO)
   codegen-units = 1    # Reduce parallel code generation units for better optimization
   panic = "abort"      # Remove unwind landing pads (reduces binary size and speeds up crash exit)
   strip = true         # Automatically strip all debug symbols and tables
   ```

2. **Run Cargo Build**:
   ```bash
   cargo build --release
   ```

3. **Compress the Binary using UPX (Optional)**:
   You can further compress the release binary using [UPX (Ultimate Packer for Executables)](https://upx.github.io/):
   ```bash
   upx --best --lzma target/release/rust_notepad
   ```
   *Note: This can shrink the binary by another 60-70% (down to ~1MB to 2MB).*

---

### Future Design & UI Improvements
To elevate the aesthetics and make it look even more premium:
1. **Window Drop Shadows & Border**: Since decorations are disabled (`.with_decorations(false)`), adding a thin 1px border (`Color32::from_gray(80)`) around the application window will prevent it from blending into dark or light wallpapers.
2. **Rounded Viewport Corners**: Configure the viewport to have rounded corners if supported by the OS, or paint rounded corners in egui for a premium native look.
3. **Smooth Tab Drag & Reordering**: Implement drag-and-drop mechanics to reorder tabs.
4. **Context Menus (Right-Click)**: Add a custom right-click context menu inside the text editor area for Cut, Copy, Paste, and Select All.
5. **Modern Scrollbar**: Style the default egui scrollbar to be thinner and rounded, fading out when not scrolling.

---

## Versi Bahasa Indonesia

### Fitur Utama
* **Menu Terkonsolidasi**: Satu tombol dropdown "Menu ☰" modern yang menampung konfigurasi File, View, dan Preferences untuk menjaga header bar tetap bersih.
* **Kontrol Jendela Bulat Modern**: Tombol kontrol jendela melingkar ala macOS/Windows hybrid (Minimal, Maksimal, dan Tutup) dengan efek hover yang mulus.
* **Seret Jendela yang Stabil**: Mekanisme penyeretan jendela tanpa bingkai (*borderless*) yang terintegrasi mulus dengan *window manager* sistem operasi (tidak mudah tersangkut).
* **Dukungan Banyak Tab**: Buka beberapa file atau draf sekaligus dalam tab yang dapat digeser (*scrollable*) dan ditutup.
* **Penyimpanan Otomatis SQLite**: Penyimpanan otomatis di latar belakang (*debounce*) ke database SQLite lokal agar draf Anda tidak pernah hilang.
* **Syntax Highlighting**: Penyorotan kode yang dapat dinyalakan/dimatikan menggunakan pustaka Rust murni `syntect`.
* **Kustomisasi Font Sistem**: Pindai dan gunakan font apa pun yang terpasang di sistem operasi Anda melalui menu preferensi.

### Cara Menjalankan
Prasyarat: Pastikan Anda telah menginstal [Rust & Cargo](https://rustup.rs/).

1. Clone atau masuk ke direktori repositori ini.
2. Bangun dan jalankan dalam mode pengembangan:
   ```bash
   cargo run
   ```
3. Bangun untuk produksi (release standar):
   ```bash
   cargo build --release
   ```
   Bineri yang dikompilasi akan berada di folder `target/release/rust_notepad`.

---

### Optimasi Ukuran Bineri
Secara default, Rust menghasilkan bineri berukuran besar karena menyertakan simbol debug dan optimasi kecepatan kompilasi. Untuk memperkecil ukuran bineri (dari ~40MB menjadi ~3MB-5MB), tambahkan konfigurasi ini ke dalam [Cargo.toml](file:///home/arief/Workings/Github/rust_notepad/Cargo.toml):

1. **Konfigurasi Profil Release**:
   Tambahkan konfigurasi berikut di bagian paling bawah file `Cargo.toml`:
   ```toml
   [profile.release]
   opt-level = "z"      # Optimasi khusus untuk memperkecil ukuran file
   lto = true           # Aktifkan Link-Time Optimization (LTO) secara penuh
   codegen-units = 1    # Kurangi unit pembuatan kode paralel untuk optimasi maksimal
   panic = "abort"      # Hapus landing pads untuk unwinding panic (mengurangi ukuran & mempercepat penutupan saat crash)
   strip = true         # Hapus semua simbol debug secara otomatis dari bineri
   ```

2. **Jalankan Pembangunan Release**:
   ```bash
   cargo build --release
   ```

3. **Kompresi Menggunakan UPX (Opsional)**:
   Gunakan alat kompresi bineri pihak ketiga seperti [UPX (Ultimate Packer for Executables)](https://upx.github.io/):
   ```bash
   upx --best --lzma target/release/rust_notepad
   ```
   *Catatan: Langkah ini dapat memangkas ukuran bineri hingga 60-70% lebih kecil lagi (menjadi sekitar 1MB hingga 2MB saja).*

---

### Rencana Peningkatan Desain & UI
Untuk meningkatkan estetika aplikasi agar terlihat lebih premium dan profesional:
1. **Garis Tepi & Bayangan Jendela**: Karena dekorasi jendela bawaan OS dimatikan (`.with_decorations(false)`), menambahkan garis tepi tipis 1px (`Color32::from_gray(80)`) di sekeliling jendela aplikasi akan mencegah jendela menyatu dengan wallpaper desktop yang senada.
2. **Sudut Jendela Melengkung (Rounded Corners)**: Konfigurasikan sudut jendela agar melengkung tipis jika didukung OS, atau gambar sudut melengkung di egui untuk memberikan tampilan modern yang premium.
3. **Pengurutan Tab (Tab Reordering)**: Terapkan kemampuan drag-and-drop untuk memindahkan urutan tab.
4. **Context Menu (Klik Kanan)**: Tambahkan menu klik kanan kustom di dalam editor teks untuk aksi Potong (Cut), Salin (Copy), Tempel (Paste), dan Pilih Semua (Select All).
5. **Scrollbar Minimalis**: Sesuaikan gaya scrollbar bawaan egui agar lebih tipis, membulat, dan memudar saat tidak digunakan.
