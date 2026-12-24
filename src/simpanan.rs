//! Simpan dan muat sesi, status, dan pilihan pemakai.

use crate::{dasar::*, log_pengvin, log_vodka, model::*, terjemah};
use serde::{Serialize, de::DeserializeOwned};
use std::{collections::BTreeMap, fs, io, path::{Path, PathBuf}, time::UNIX_EPOCH};

pub fn muat<T: DeserializeOwned>(path: &Path) -> Option<T> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

pub fn simpan<T: Serialize>(path: &Path, isi: &T) -> io::Result<()> {
    tulis(path, &serde_json::to_string(isi)?)
}

/// Semua sesi, terbaru di depan.
pub fn semua_sesi(lok: &Lokasi) -> Vec<Sesi> {
    let mut v: Vec<Sesi> = isi_folder(&lok.sesi()).iter().filter(|f| nama(f).ends_with(".json")).filter_map(|f| {
        let mut s: Option<Sesi> = muat(f);
        match &mut s {
            Some(s) => terjemah::sesi(s),
            None => eprintln!("{}: tidak bisa dibaca", f.display()),
        }
        s
    }).collect();
    v.sort_by_key(|s| std::cmp::Reverse(s.mulai));
    v
}

pub fn pengguna(lok: &Lokasi) -> Pengguna {
    muat(&lok.data.join("pengguna.json")).unwrap_or_default()
}

/// Baca, ubah, lalu tulis lagi, supaya dua jendela tidak saling menimpa.
pub fn ubah_pengguna(lok: &Lokasi, f: impl FnOnce(&mut Pengguna)) -> Pengguna {
    let mut p = pengguna(lok);
    f(&mut p);
    if let Err(e) = simpan(&lok.data.join("pengguna.json"), &p) {
        eprintln!("pilihan tidak tersimpan: {e}");
    }
    p
}

#[derive(Default)]
pub struct HasilImpor {
    pub baru: Vec<Sesi>,
    pub gagal: Vec<String>,
}

/// Olah log yang belum tercatat, atau semuanya kalau `ulang`.
pub fn impor(lok: &Lokasi, ulang: bool) -> HasilImpor {
    let mut hasil = HasilImpor::default();
    for js in isi_folder(&lok.runs).iter().filter(|f| nama(f).starts_with('2') && nama(f).ends_with(".json")) {
        let tujuan = lok.sesi().join(nama(js));
        if tujuan.exists() && !ulang {
            continue;
        }
        match log_pengvin::olah(js, lok) {
            Ok(Some(mut s)) if !s.potongan.is_empty() => {
                if s.pemain.is_none() {
                    s.pemain = muat::<Sesi>(&tujuan).and_then(|l| l.pemain);
                }
                match simpan(&tujuan, &s) {
                    Ok(()) => hasil.baru.push(s),
                    Err(e) => hasil.gagal.push(format!("{}: {e}", s.id)),
                }
            }
            Ok(_) => {}
            Err(e) => hasil.gagal.push(format!("{}: {e}", nama(js))),
        }
    }
    impor_vodka(lok, &log_vodka_windows(lok), ulang);
    hasil
}

fn log_vodka_windows(lok: &Lokasi) -> Vec<PathBuf> {
    isi_folder(&lok.windows).iter().flat_map(|u| isi_folder(&u.join("AppData/Roaming/app.skuza.vodka/logs")))
        .filter(|f| nama(f).starts_with("launcher.log")).collect()
}

/// Ambil sesi baru dari log Vodka. Berkas yang tidak berubah sejak terakhir dilewati.
pub fn impor_vodka(lok: &Lokasi, berkas: &[PathBuf], ulang: bool) {
    let catat = lok.data.join("vodka.json");
    let mut lihat: BTreeMap<String, String> = muat(&catat).unwrap_or_default();
    let awal = lihat.clone();
    for f in berkas {
        let Ok(m) = fs::metadata(f) else { continue };
        let ubah = m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos());
        let (kunci, tanda) = (f.display().to_string(), format!("{ubah}:{}", m.len()));
        if lihat.get(&kunci) == Some(&tanda) && !ulang {
            continue;
        }
        let Ok(isi) = fs::read(f) else { continue };
        for s in log_vodka::olah(&String::from_utf8_lossy(&isi)) {
            let tujuan = lok.sesi().join(format!("{}.json", s.id));
            if ulang || !tujuan.exists() {
                if let Err(e) = simpan(&tujuan, &s) {
                    eprintln!("{}: {e}", s.id);
                }
            }
        }
        lihat.insert(kunci, tanda);
    }
    if lihat != awal {
        let _ = simpan(&catat, &lihat);
    }
}
