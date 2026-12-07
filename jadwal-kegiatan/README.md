# jadwal-kegiatan

Aplikasi CLI untuk mencatat dan mengelola jadwal kegiatan, ditulis dengan Rust. Data disimpan sebagai JSON di `data/jadwal.json` (dibuat otomatis di direktori kerja).

## Build

```powershell
cargo build --release
```

Binary hasil build: `target\release\jadwal-kegiatan.exe`

Menjalankan seluruh test:

```powershell
cargo test
```

## Perintah

### Tambah kegiatan

```powershell
.\target\release\jadwal-kegiatan.exe tambah --judul "Rapat Bulanan" --tanggal "2026-12-15 09:00" --lokasi "Ruang Rapat A" --pj "Budi" --catatan "Bawa notulensi"
```

- `--judul` dan `--tanggal` wajib; format tanggal `YYYY-MM-DD HH:MM`.
- `--lokasi`, `--pj`, `--catatan`, `--status` opsional; status: `terjadwal`, `selesai`, `dibatalkan`.

### Lihat kegiatan

```powershell
.\target\release\jadwal-kegiatan.exe lihat                 # semua kegiatan (tabel)
.\target\release\jadwal-kegiatan.exe lihat --id <UUID>     # detail satu kegiatan
```

### Ubah kegiatan

```powershell
.\target\release\jadwal-kegiatan.exe ubah --id <UUID> --lokasi "Aula Utama" --status dibatalkan
```

Semua field opsional; hanya yang diberikan yang diubah.

### Hapus kegiatan

```powershell
.\target\release\jadwal-kegiatan.exe hapus --id <UUID>
```

Muncul konfirmasi (y/n) sebelum menghapus.

## Lokasi file data

`data/jadwal.json` pada direktori kerja saat aplikasi dijalankan. Jika file belum ada, aplikasi menganggap belum ada kegiatan dan membuatnya otomatis saat pertama kali menyimpan.
