# Implementation Plan

## Overview

Rencana implementasi aplikasi CLI Rust `jadwal-kegiatan`: inisialisasi proyek, modul penyimpanan JSON, empat perintah CRUD, lalu integration tests. Bahasa implementasi: **Rust**.

## Notes

- Semua perintah mengikuti struktur CLI pada design.md (tambah/lihat/ubah/hapus).
- File data berada di `data/jadwal.json` relatif terhadap current working directory saat binary dijalankan.
- Property 1 (round-trip) diuji dengan loop 100 iterasi di unit tests `store`, tanpa library property-based eksternal.

## Tasks

- [x] 1. Inisialisasi proyek dan dependensi
  - [x] 1.1 Jalankan `cargo init jadwal-kegiatan` di root workspace, tambahkan dependensi `clap` (derive), `serde`, `serde_json`, `chrono`, `uuid` (v4) di `Cargo.toml`. _Requirements: semua_
  - [x] 1.2 Buat modul `models.rs` berisi `struct Kegiatan` dan `enum Status` (serde, `rename_all = "lowercase"`) beserta `impl Status { from_str }`. _Requirements: 3.3_

- [x] 2. Penyimpanan data
  - [x] 2.1 Buat modul `store.rs` dengan `muat_semua` (file hilang → `Vec::new()`, JSON rusak → `AppError::DataRusak`) dan `simpan_semua` (buat direktori, tulis pretty JSON). _Requirements: 5.1, 5.2, 5.3_
  - [x] 2.2 Tulis unit tests `store`: file baru dibuat otomatis, JSON rusak menolak tanpa menimpa file, round-trip 100 iterasi (Property 1 dari design). _Requirements: 5.1, 5.2, 5.3_

- [ ] 3. Perintah CLI
  - [x] 3.1 Buat `main.rs` dengan `clap` derive: subcommand `tambah`, `lihat`, `ubah`, `hapus` beserta argumen masing-masing (opsi `--lokasi`, `--pj`, `--catatan`, `--status` untuk `tambah`/`ubah`). _Requirements: 1.1, 2.1, 2.3, 3.1, 4.1_
  - [x] 3.2 Buat `error.rs` berisi `AppError` beserta implementasi `Display` dan konversi dari `io::Error`/`serde_json::Error`; tangani di `main` dengan exit code ≠ 0. _Requirements: 1.2, 1.3, 3.2, 4.2, 5.3_
  - [-] 3.3 Implementasikan `tambah` di `commands.rs`: validasi judul wajib, validasi tanggal `YYYY-MM-DD HH:MM` dengan `chrono`, generate UUID v4, status default `terjadwal`, konfirmasi tampilan. _Requirements: 1.1, 1.2, 1.3, 6.1, 6.2_
  - [~] 3.4 Implementasikan `lihat`: tampilkan tabel semua kegiatan, pesan bila kosong, detail per `--id`. _Requirements: 2.1, 2.2, 2.3_
  - [~] 3.5 Implementasikan `ubah`: cari per ID, perbarui field yang diberikan, validasi status, tampilkan versi terbaru. _Requirements: 3.1, 3.2, 3.3_
  - [~] 3.6 Implementasikan `hapus`: konfirmasi y/n via stdin, hapus atau pertahankan. _Requirements: 4.1, 4.2, 4.3_

- [ ] 4. Pengujian dan verifikasi
  - [~] 4.1 Tulis integration tests di `tests/cli.rs` dengan `assert_cmd` dan `predicates`: tambah valid, tambah tanpa judul, tambah tanggal salah, lihat kosong, lihat isi, ubah, ubah status tidak valid, ubah ID tidak ada, hapus, hapus ID tidak ada, batal hapus. _Requirements: 1.1–1.3, 2.1–2.3, 3.1–3.3, 4.1–4.3_
  - [~] 4.2 Tambahkan dependensi dev `assert_cmd` dan `predicates`, jalankan `cargo test`, pastikan semua lulus. _Requirements: semua_
  - [~] 4.3 Jalankan `cargo build --release` dan uji manual semua perintah dengan file `data/jadwal.json` sungguhan. _Requirements: semua_

## Task Dependency Graph

```json
{
  "waves": [
    { "id": 0, "tasks": ["1.1", "1.2"] },
    { "id": 1, "tasks": ["2.1", "2.2"] },
    { "id": 2, "tasks": ["3.1", "3.2"] },
    { "id": 3, "tasks": ["3.3", "3.4", "3.5", "3.6"] },
    { "id": 4, "tasks": ["4.1", "4.2", "4.3"] }
  ]
}
```
