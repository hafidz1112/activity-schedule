//! Logika perintah CLI: dispatch subcommand ke fungsi per perintah.
//! Implementasi penuh dikerjakan pada task 3.3–3.6.

use crate::error::AppError;
use crate::models::{Kegiatan, Status};
use crate::store;
use std::path::PathBuf;

use crate::{Cli, Commands};

/// Dispatch subcommand dari CLI ke fungsi per perintah.
pub fn jalankan(cli: &Cli) -> Result<(), AppError> {
    let path: PathBuf = store::path_data_default();
    match &cli.command {
        Commands::Tambah {
            judul,
            tanggal,
            lokasi,
            pj,
            catatan,
            status,
        } => tambah(
            judul,
            tanggal,
            lokasi.as_deref(),
            pj.as_deref(),
            catatan.as_deref(),
            status.as_deref(),
            &path,
        ),
        Commands::Lihat { id } => lihat(id.as_deref(), &path),
        Commands::Ubah {
            id,
            judul,
            tanggal,
            lokasi,
            pj,
            catatan,
            status,
        } => ubah(
            id,
            judul.as_deref(),
            tanggal.as_deref(),
            lokasi.as_deref(),
            pj.as_deref(),
            catatan.as_deref(),
            status.as_deref(),
            &path,
        ),
        Commands::Hapus { id } => hapus(id, &path),
    }
}

/// Tambah kegiatan baru (Requirements 1.1–1.3).
#[allow(clippy::too_many_arguments)]
fn tambah(
    judul: &str,
    tanggal: &str,
    lokasi: Option<&str>,
    pj: Option<&str>,
    catatan: Option<&str>,
    status: Option<&str>,
    path: &std::path::Path,
) -> Result<(), AppError> {
    // Requirement 1.2: judul wajib, tidak boleh kosong setelah trim.
    let judul_bersih = judul.trim();
    if judul_bersih.is_empty() {
        return Err(AppError::field_kosong("Judul"));
    }

    // Requirement 1.3: tanggal harus berformat "YYYY-MM-DD HH:MM".
    let tanggal_bersih = tanggal.trim();
    chrono::NaiveDateTime::parse_from_str(tanggal_bersih, "%Y-%m-%d %H:%M")
        .map_err(|_| AppError::format_tanggal(tanggal_bersih))?;

    // Status: parse bila diberikan; default terjadwal (Requirements 1.1, 3.3).
    let status = match status {
        Some(s) => Status::from_str(s).map_err(|_| AppError::status_tidak_valid(s))?,
        None => Status::Terjadwal,
    };

    // Requirement 6.1/6.2: ID unik UUID v4.
    let kegiatan_baru = Kegiatan {
        id: uuid::Uuid::new_v4().to_string(),
        judul: judul_bersih.to_string(),
        tanggal_waktu: tanggal_bersih.to_string(),
        lokasi: lokasi.unwrap_or_default().to_string(),
        penanggung_jawab: pj.unwrap_or_default().to_string(),
        catatan: catatan.unwrap_or_default().to_string(),
        status,
    };

    let mut daftar = store::muat_semua(path)?;
    daftar.push(kegiatan_baru.clone());
    store::simpan_semua(path, &daftar)?;

    // Requirement 1.1: konfirmasi tampilan.
    println!(
        "Kegiatan ditambahkan: {} — {} ({})",
        kegiatan_baru.id, kegiatan_baru.judul, kegiatan_baru.tanggal_waktu
    );
    Ok(())
}

/// Lihat semua kegiatan atau satu kegiatan (Requirements 2.1–2.3). Implementasi: task 3.4.
fn lihat(_id: Option<&str>, _path: &std::path::Path) -> Result<(), AppError> {
    Ok(())
}

/// Ubah kegiatan berdasarkan ID (Requirements 3.1–3.3). Implementasi: task 3.5.
#[allow(clippy::too_many_arguments)]
fn ubah(
    _id: &str,
    _judul: Option<&str>,
    _tanggal: Option<&str>,
    _lokasi: Option<&str>,
    _pj: Option<&str>,
    _catatan: Option<&str>,
    _status: Option<&str>,
    _path: &std::path::Path,
) -> Result<(), AppError> {
    Ok(())
}

/// Hapus kegiatan berdasarkan ID (Requirements 4.1–4.3). Implementasi: task 3.6.
fn hapus(_id: &str, _path: &std::path::Path) -> Result<(), AppError> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU32, Ordering};

    /// Direktori sementara unik per pemanggilan test.
    fn tempdir(nama: &str) -> PathBuf {
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir()
            .join("jadwal-kegiatan-cmd-tests")
            .join(format!("{}-{}-{}", nama, std::process::id(), n));
        fs::create_dir_all(&dir).expect("gagal membuat direktori temp");
        dir
    }

    // Requirement 1.1/6.1: tambah valid → tersimpan dengan UUID v4, status default terjadwal.
    #[test]
    fn tambah_valid_menyimpan_kegiatan_baru() {
        let dir = tempdir("tambah-valid");
        let path = dir.join("data").join("jadwal.json");

        tambah(
            "Rapat Bulanan",
            "2026-12-15 09:00",
            Some("Ruang A"),
            Some("Budi"),
            Some("tes"),
            None,
            &path,
        )
        .expect("tambah harus sukses");

        let daftar = store::muat_semua(&path).expect("muat harus sukses");
        assert_eq!(daftar.len(), 1);
        let k = &daftar[0];
        assert_eq!(k.judul, "Rapat Bulanan");
        assert_eq!(k.tanggal_waktu, "2026-12-15 09:00");
        assert_eq!(k.lokasi, "Ruang A");
        assert_eq!(k.penanggung_jawab, "Budi");
        assert_eq!(k.catatan, "tes");
        assert_eq!(k.status, crate::models::Status::Terjadwal);
        // UUID v4: versi nibble 4.
        assert_eq!(k.id.as_bytes().get(14), Some(&b'4'));
        assert_eq!(k.id.matches('-').count(), 4, "UUID harus punya 5 segmen");
    }

    // Requirement 1.2: judul kosong / spasi → error field kosong, tidak menulis file.
    #[test]
    fn tambah_judul_kosong_ditolak() {
        let dir = tempdir("judul-kosong");
        let path = dir.join("data").join("jadwal.json");
        for judul in ["", "   ", "\t\n"] {
            let err = tambah(judul, "2026-12-15 09:00", None, None, None, None, &path)
                .expect_err("judul kosong harus error");
            match err {
                AppError::InputTidakValid(pesan) => {
                    assert!(pesan.to_lowercase().contains("judul"), "pesan: {}", pesan);
                }
                lain => panic!("harusnya InputTidakValid, dapat: {:?}", lain),
            }
        }
        assert!(!path.exists(), "tidak boleh ada file data tertulis");
    }

    // Requirement 1.3: format tanggal salah → error menyebut format, tidak menulis file.
    #[test]
    fn tambah_format_tanggal_salah_ditolak() {
        let dir = tempdir("tanggal-salah");
        let path = dir.join("data").join("jadwal.json");
        for tanggal in ["besok", "15-12-2026 09:00", "2026-12-15", "2026-12-15 9:00", "2026-13-45 09:00"] {
            let err = tambah("Rapat", tanggal, None, None, None, None, &path)
                .expect_err("tanggal salah harus error");
            match err {
                AppError::InputTidakValid(pesan) => {
                    assert!(pesan.contains("YYYY-MM-DD HH:MM"), "pesan: {}", pesan);
                }
                lain => panic!("harusnya InputTidakValid, dapat: {:?}", lain),
            }
        }
        assert!(!path.exists(), "tidak boleh ada file data tertulis");
    }

    // Requirement 3.3: status tidak valid ditolak; status sah diterima.
    #[test]
    fn tambah_status_valid_dan_tidak_valid() {
        let dir = tempdir("status");
        let path_ok = dir.join("ok.json");
        tambah(
            "Kegiatan",
            "2026-01-01 10:00",
            None,
            None,
            None,
            Some("selesai"),
            &path_ok,
        )
        .expect("status selesai harus diterima");
        let daftar = store::muat_semua(&path_ok).unwrap();
        assert_eq!(daftar[0].status, crate::models::Status::Selesai);

        let path_err = dir.join("err.json");
        let err = tambah(
            "Kegiatan",
            "2026-01-01 10:00",
            None,
            None,
            None,
            Some("batal"),
            &path_err,
        )
        .expect_err("status batal harus error");
        let pesan = err.to_string();
        assert!(pesan.contains("terjadwal, selesai, dibatalkan"), "pesan: {}", pesan);
        assert!(!path_err.exists());
    }

    // Requirement 6.2: menambah dua kali menghasilkan ID berbeda.
    #[test]
    fn tambah_dua_kali_id_unik() {
        let dir = tempdir("id-unik");
        let path = dir.join("data").join("jadwal.json");
        tambah("A", "2026-01-01 10:00", None, None, None, None, &path).unwrap();
        tambah("B", "2026-01-02 11:00", None, None, None, None, &path).unwrap();
        let daftar = store::muat_semua(&path).unwrap();
        assert_eq!(daftar.len(), 2);
        assert_ne!(daftar[0].id, daftar[1].id);
    }
}
