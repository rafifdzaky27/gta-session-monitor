//! Layar mana yang harus tampil di monitor kedua, dari data terakhir pencatat.

use crate::model::{Keadaan, Live, Status};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tampil {
    Main,
    /// Game jalan, belum ada fps.
    Mulai,
    TidakJalan,
    Mengolah,
    /// Pencatat tidak menulis lagi.
    Berhenti,
}

const BASI: i64 = 15;

pub fn tampil(live: Option<&Live>, s: &Status, kini: i64) -> Tampil {
    let umur = live.map_or(i64::MAX, |l| kini - l.t);
    // Pencatat tidak menulis data live selama mengolah.
    if s.keadaan == Keadaan::Mengolah && umur < 8 * BASI {
        return Tampil::Mengolah;
    }
    match live {
        Some(l) if umur <= BASI => {
            let ada_fps = l.kini.fps.is_some() || l.kini.menu || !l.jendela.is_empty() || l.jejak.iter().any(|j| j[0].is_some());
            if !l.main { Tampil::TidakJalan } else if ada_fps { Tampil::Main } else { Tampil::Mulai }
        }
        _ => Tampil::Berhenti,
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use crate::model::Ukuran;

    #[test]
    fn semua_keadaan() {
        let s = |keadaan| Status { keadaan, hasil: None, gagal: None };
        let l = |main, fps| Live { t: 100, main, kini: Ukuran { fps, ..Ukuran::default() }, ..Live::default() };
        let catat = s(Keadaan::Mencatat);
        assert_eq!(tampil(Some(&l(true, Some(30.0))), &catat, 110), Tampil::Main);
        assert_eq!(tampil(Some(&l(true, None)), &catat, 110), Tampil::Mulai);
        // Loading di tengah main tidak kembali ke layar "game sedang dibuka".
        assert_eq!(tampil(Some(&Live { jejak: vec![[Some(30.0), None, None, None, None, None], [None; 6]], ..l(true, None) }), &catat, 110), Tampil::Main);
        assert_eq!(tampil(Some(&l(false, None)), &s(Keadaan::Menunggu), 110), Tampil::TidakJalan);
        assert_eq!(tampil(Some(&l(true, Some(30.0))), &catat, 116), Tampil::Berhenti);
        assert_eq!(tampil(Some(&l(false, None)), &s(Keadaan::Mengolah), 130), Tampil::Mengolah);
        assert_eq!(tampil(None, &s(Keadaan::Mengolah), 130), Tampil::Berhenti);
    }
}
