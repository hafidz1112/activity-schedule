# Design Document

## Overview

Aplikasi CLI `jadwal-kegiatan` dibangun dengan Rust murni dan library minimal. Data disimpan sebagai array JSON di satu file lokal. Semua interaksi dilakukan via argumen terminal menggunakan `clap`, serialisasi data menggunakan `serde_json`, dan ID unik dihasilkan menggunakan `uuid`.

## Key Decisions

- **CLI Parser**: `clap` v4 (derive API) — ergonomis dan zero runtime overhead.
- **Serialisasi**: `serde` + `serde_json` — standard de-facto di Rust untuk JSON.
- **ID unik**: `uuid` v1 crate, UUID v4 acak — dijamin unik antar kegiatan (Requirement 6).
- **Format tanggal/waktu**: `chrono` crate, format `YYYY-MM-DD HH:MM` — mudah divalidasi dan dibaca manusia.
- **Penyimpanan**: File tunggal `data/jadwal.json` di direktori kerja — sederhana, tidak memerlukan server (Requirement 5).

## Architecture

```mermaid
flowchart TD
    User["Pengguna (Terminal)"]
    CLI["main.rs\n(CLI entry point, clap)"]
    CMD["commands.rs\n(Logika perintah)"]
    STORE["store.rs\n(Baca/tulis JSON)"]
    MODEL["models.rs\n(Struct Kegiatan, Status)"]
    FILE["data/jadwal.json"]

    User -->|"args"| CLI
    CLI -->|"Command enum"| CMD
    CMD -->|"load/save"| STORE
    CMD -->|"types"| MODEL
    STORE -->|"r/w"| FILE
```

## Components and Interfaces

### `models.rs`

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Kegiatan {
    pub id: String,          // UUID v4
    pub judul: String,
    pub tanggal_waktu: String, // "YYYY-MM-DD HH:MM"
    pub lokasi: String,
    pub penanggung_jawab: String,
    pub catatan: String,
    pub status: Status,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Terjadwal,
    Selesai,
    Dibatalkan,
}
```

`Status` dapat di-parse dari string; input tidak valid menghasilkan error dini (Requirement 3.3).

### `store.rs`

```rust
pub fn muat_semua(path: &Path) -> Result<Vec<Kegiatan>, AppError>
pub fn simpan_semua(path: &Path, daftar: &[Kegiatan]) -> Result<(), AppError>
```

- `muat_semua`: Jika file tidak ada → kembalikan `Vec::new()` (Requirement 5.2). Jika JSON rusak → kembalikan `AppError::DataRusak` (Requirement 5.3).
- `simpan_semua`: Tulis atomik dengan `serde_json::to_string_pretty` → buat direktori jika belum ada.

### `commands.rs`

| Fungsi | Requirement |
|---|---|
| `tambah(args, path)` | 1.1 – 1.3 |
| `lihat(id: Option, path)` | 2.1 – 2.3 |
| `ubah(args, path)` | 3.1 – 3.3 |
| `hapus(id, path)` | 4.1 – 4.3 |

Setiap fungsi memanggil `muat_semua`, melakukan operasi, lalu memanggil `simpan_semua`.

### `main.rs`

Mendefinisikan `Cli` dan `Commands` via `clap` derive, meneruskan argumen ke `commands.rs`, menangkap semua `AppError` dan mencetak ke stderr dengan kode keluar ≠ 0.

## Data Models

### File `data/jadwal.json`

```json
[
  {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "judul": "Rapat Bulanan",
    "tanggal_waktu": "2026-12-15 09:00",
    "lokasi": "Ruang Rapat A",
    "penanggung_jawab": "Budi",
    "catatan": "Bawa notulensi bulan lalu",
    "status": "terjadwal"
  }
]
```

Field semua wajib ada; field opsional seperti `lokasi`, `penanggung_jawab`, `catatan` dapat berupa string kosong.

## CLI Commands

```
jadwal-kegiatan tambah --judul "Rapat" --tanggal "2026-12-15 09:00" [--lokasi ...] [--pj ...] [--catatan ...]
jadwal-kegiatan lihat [--id <UUID>]
jadwal-kegiatan ubah --id <UUID> [--judul ...] [--tanggal ...] [--lokasi ...] [--pj ...] [--catatan ...] [--status ...]
jadwal-kegiatan hapus --id <UUID>
```

## Error Handling

```rust
#[derive(Debug)]
pub enum AppError {
    IoError(std::io::Error),
    JsonError(serde_json::Error),
    DataRusak(String),
    TidakDitemukan(String),
    InputTidakValid(String),
}
```

| Skenario | Error | Output |
|---|---|---|
| Field wajib kosong | `InputTidakValid` | Pesan ke stderr |
| Format tanggal salah | `InputTidakValid` | Format yang diharapkan |
| ID tidak ditemukan | `TidakDitemukan` | "Kegiatan tidak ditemukan: {id}" |
| JSON rusak | `DataRusak` | "File data rusak. Periksa: data/jadwal.json" |
| Status tidak valid | `InputTidakValid` | "Status harus: terjadwal, selesai, dibatalkan" |

## Correctness Properties

Sebagian besar perilaku aplikasi adalah CRUD sederhana yang diuji dengan example-based tests (lihat Testing Strategy). Satu properti yang layak diuji formal adalah round-trip serialisasi JSON:

### Property 1: Round-trip penyimpanan

Untuk setiap daftar `Vec<Kegiatan>` yang valid, `simpan_semua` diikuti `muat_semua` pada file yang sama menghasilkan daftar yang identik dengan aslinya.

**Validates: Requirements 5.1, 5.2**

Diuji dengan loop 100 iterasi yang menghasilkan daftar acak (jumlah dan isi field bervariasi), disimpan, dimuat, dan dibandingkan. Tidak diperlukan library property-based eksternal; loop deterministik cukup untuk properti ini.

## Testing Strategy

Karena ini adalah aplikasi CRUD sederhana dengan logika deterministik, pengujian paling tepat menggunakan **example-based tests** (integration test) dan **unit tests**, bukan property-based testing.

- **Unit tests** di tiap modul (`store`, `models`, `commands`) menguji kasus normal dan error per fungsi.
- **Integration tests** di `tests/` menjalankan skenario end-to-end dengan file JSON sementara.
- Tidak menggunakan property-based testing karena semua perilaku dapat dicakup oleh example tests dengan coverage tinggi.

### Rencana Pengujian

| Test | Jenis | Requirement |
|---|---|---|
| Tambah kegiatan valid | Unit | 1.1 |
| Tambah tanpa judul | Unit | 1.2 |
| Tambah format tanggal salah | Unit | 1.3 |
| Lihat daftar ada isi | Integration | 2.1 |
| Lihat daftar kosong | Unit | 2.2 |
| Lihat detail per ID | Integration | 2.3 |
| Ubah field valid | Integration | 3.1 |
| Ubah ID tidak ada | Unit | 3.2 |
| Ubah status tidak valid | Unit | 3.3 |
| Hapus kegiatan | Integration | 4.1 |
| Hapus ID tidak ada | Unit | 4.2 |
| Batal hapus | Integration | 4.3 |
| File baru dibuat otomatis | Unit | 5.2 |
| File JSON rusak | Unit | 5.3 |
| ID unik per kegiatan | Unit | 6.1, 6.2 |
