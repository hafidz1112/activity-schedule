# Requirements Document

## Introduction

Aplikasi CLI berbasis Rust untuk mencatat jadwal kegiatan sebuah organisasi. Aplikasi berjalan di terminal, data disimpan sebagai file JSON lokal, dan mencakup operasi CRUD dasar (tambah, lihat, ubah, hapus kegiatan). Tujuan utamanya adalah kesederhanaan: semua fitur berjalan dengan benar tanpa dependensi eksternal seperti database server.

## Glossary

- **Aplikasi**: Program CLI `jadwal-kegiatan` yang dibangun dengan Rust.
- **Kegiatan**: Satu entri jadwal organisasi yang terdiri dari judul, tanggal/waktu, lokasi, penanggung jawab, catatan, dan status.
- **Status**: Nilai keadaan sebuah kegiatan: `terjadwal`, `selesai`, atau `dibatalkan`.
- **Penanggung jawab**: Nama anggota organisasi yang bertanggung jawab atas kegiatan.
- **Penyimpanan**: File JSON lokal (mis. `data/jadwal.json`) yang menyimpan seluruh daftar kegiatan.
- **Pengguna**: Anggota organisasi yang menjalankan Aplikasi dari terminal.

## Requirements

### Requirement 1: Menambah kegiatan

**User Story:** Sebagai pengguna, saya ingin menambah kegiatan baru agar jadwal organisasi tercatat.

#### Acceptance Criteria

- 1.1 WHEN pengguna menjalankan perintah tambah dengan judul dan tanggal/waktu yang valid, THEN THE Aplikasi SHALL menyimpan kegiatan baru dengan field judul, tanggal/waktu, lokasi, penanggung jawab, catatan, dan status `terjadwal`, lalu menampilkan konfirmasi berisi identitas kegiatan.
- 1.2 WHEN pengguna menjalankan perintah tambah tanpa judul, THEN THE Aplikasi SHALL menolak penyimpanan dan menampilkan pesan kesalahan yang menjelaskan field yang kurang.
- 1.3 WHEN pengguna memasukkan tanggal/waktu dalam format yang tidak dikenali, THEN THE Aplikasi SHALL menolak input dan menampilkan format tanggal yang diharapkan.

### Requirement 2: Melihat daftar kegiatan

**User Story:** Sebagai pengguna, saya ingin melihat seluruh kegiatan agar saya tahu agenda organisasi.

#### Acceptance Criteria

- 2.1 WHEN pengguna menjalankan perintah lihat, THEN THE Aplikasi SHALL menampilkan semua kegiatan yang tersimpan dalam bentuk tabel yang memuat judul, tanggal/waktu, lokasi, penanggung jawab, dan status.
- 2.2 WHEN pengguna menjalankan perintah lihat dan tidak ada kegiatan tersimpan, THEN THE Aplikasi SHALL menampilkan pesan bahwa belum ada kegiatan.
- 2.3 WHEN pengguna menjalankan perintah lihat dengan identitas kegiatan tertentu, THEN THE Aplikasi SHALL menampilkan detail lengkap satu kegiatan tersebut.

### Requirement 3: Mengubah kegiatan

**User Story:** Sebagai pengguna, saya ingin mengubah kegiatan agar jadwal tetap akurat saat ada perubahan.

#### Acceptance Criteria

- 3.1 WHEN pengguna menjalankan perintah ubah dengan identitas kegiatan dan field yang valid, THEN THE Aplikasi SHALL memperbarui field tersebut dan menampilkan kegiatan versi terbaru.
- 3.2 WHEN pengguna menjalankan perintah ubah dengan identitas yang tidak ditemukan, THEN THE Aplikasi SHALL menampilkan pesan bahwa kegiatan tidak ditemukan tanpa mengubah data lain.
- 3.3 WHEN pengguna mengubah status kegiatan dengan nilai di luar `terjadwal`, `selesai`, atau `dibatalkan`, THEN THE Aplikasi SHALL menolak nilai tersebut dan menampilkan daftar status yang sah.

### Requirement 4: Menghapus kegiatan

**User Story:** Sebagai pengguna, saya ingin menghapus kegiatan yang tidak lagi relevan.

#### Acceptance Criteria

- 4.1 WHEN pengguna menjalankan perintah hapus dengan identitas kegiatan yang ada, THEN THE Aplikasi SHALL menghapus kegiatan tersebut, meminta konfirmasi, dan menampilkan konfirmasi penghapusan.
- 4.2 WHEN pengguna menjalankan perintah hapus dengan identitas yang tidak ditemukan, THEN THE Aplikasi SHALL menampilkan pesan bahwa kegiatan tidak ditemukan.
- 4.3 IF pengguna membatalkan konfirmasi penghapusan, THEN THE Aplikasi SHALL mempertahankan kegiatan tanpa perubahan.

### Requirement 5: Penyimpanan data

**User Story:** Sebagai pengguna, saya ingin data tersimpan permanen agar jadwal tidak hilang saat aplikasi ditutup.

#### Acceptance Criteria

- 5.1 THE Aplikasi SHALL menyimpan seluruh kegiatan dalam satu file JSON di `data/jadwal.json` pada setiap perubahan data.
- 5.2 WHEN Aplikasi dijalankan dan file `data/jadwal.json` belum ada, THEN THE Aplikasi SHALL membuat file baru dengan daftar kosong.
- 5.3 WHEN file `data/jadwal.json` berisi JSON yang rusak, THEN THE Aplikasi SHALL menampilkan pesan kesalahan yang jelas tanpa menghapus atau menimpa file tersebut.

### Requirement 6: Identitas kegiatan

**User Story:** Sebagai pengguna, saya ingin setiap kegiatan punya identitas unik agar bisa dirujuk saat mengubah atau menghapus.

#### Acceptance Criteria

- 6.1 THE Aplikasi SHALL memberi setiap kegiatan identitas unik yang dijamin berbeda dari seluruh kegiatan lain.
- 6.2 WHEN dua kegiatan ditambahkan pada waktu yang hampir bersamaan, THEN THE Aplikasi SHALL menghasilkan identitas yang berbeda untuk keduanya.
