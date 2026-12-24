//! Satu baris di daftar sesi: ringkasannya, garis menitnya, dan colokan di tepi kanannya.

use crate::{gaya::*, garis::Lukisan, isi::garis_menit, papan::*};
use catatan_gta::{banding::*, model::*, terjemah};
use gtk::{Align, Box as Kotak, ListBoxRow, prelude::*};

/// Peran sesi ini terhadap yang sedang dibuka.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Peran {
    Biasa,
    Ini,
    Lawan,
    Ditarik,
    /// Tersambung ke setting yang lain di "By setting".
    Ikut,
    /// Tersambung ke setting yang sama dengan sesi yang dibuka.
    Sama,
}

pub struct Baris {
    pub id: String,
    pub baris: ListBoxRow,
    /// Bagian yang bisa ditarik, dan bulatannya.
    pub pegangan: Kotak,
    pub colokan: Kotak,
    peran: Tulisan,
    ket: Tulisan,
    garis: Lukisan<Warna>,
}

fn keterangan(s: &Sesi, p: &Pengguna) -> (String, Warna) {
    let menit = format!("{} min", angka(s.ringkas.menit, 0));
    if s.ringkas.menit < MIN_MENIT {
        return (menit + ", too short to compare", KUNING);
    }
    let mut v = vec![menit, s.ringkas.patah.map_or("frame gaps not recorded".into(), |x| format!("hitching {}", persen(x)))];
    v.extend(p.catatan.get(&s.id).iter().flat_map(|c| &c.rasa).map(|r| terjemah::rasa(r).to_string()));
    if p.patokan.as_ref() == Some(&s.id) {
        v.push("baseline".into());
    }
    (v.join(", "), REDUP)
}

impl Baris {
    pub fn baru(s: &Sesi, p: &Pengguna) -> Self {
        let papan = Papan::baru(404., 92., false);
        papan.tulis(di(16., 8.), tebal(17., TERANG), &tanggal(s.mulai));
        let peran = papan.tulis(di(142., 11.), biasa(15., TERANG), "");
        papan.tulis(Letak { jangkar: 1., ..di(376., 8.) }, tebal(17., TERANG), &s.ringkas.fps.map_or("–".into(), |f| angka(f, 1) + " fps"));
        let t = Tulisan::baru(biasa(15., 0xD6DEDB), &format!("{}, {}", s.port, ringkas_setting(s))).muat(352.);
        papan.taruh(&t.label, di(16., 32.));
        let (ket, warna) = keterangan(s, p);
        let ket = Tulisan::baru(biasa(15., warna), &ket).muat(352.);
        papan.taruh(&ket.label, di(16., 51.));
        let garis = garis_menit(352, s, 0x9FB0AE);
        papan.taruh(&garis.area, di(16., 72.));
        let colokan = Kotak::builder().css_classes(["colok"]).halign(Align::End).valign(Align::Center).hexpand(true).build();
        let pegangan = Kotak::builder().tooltip_text("Drag to the PC to compare").build();
        pegangan.set_cursor_from_name(Some("grab"));
        pegangan.append(&colokan);
        papan.taruh(&pegangan, kotak(361., 24., 44., 44.));
        let baris = ListBoxRow::builder().child(&papan.akar).build();
        Self { id: s.id.clone(), baris, pegangan, colokan, peran, ket, garis }
    }

    pub fn perbarui_ket(&self, s: &Sesi, p: &Pengguna) {
        let (teks, warna) = keterangan(s, p);
        self.ket.tulis(&teks, warna);
    }

    pub fn atur(&self, p: Peran) {
        let (teks, warna, garis, kelas) = match p {
            Peran::Biasa => ("", TERANG, 0x9FB0AE, ""),
            Peran::Ini => ("this session", TERANG, TERANG, "ini"),
            Peran::Lawan => ("compared with", LAMA, LAMA, "lawan"),
            Peran::Ditarik => ("dragging", LAMA, LAMA, "lawan"),
            Peran::Ikut => ("", TERANG, 0x9FB0AE, "ikut"),
            Peran::Sama => ("", TERANG, 0x9FB0AE, "ini"),
        };
        self.peran.tulis(teks, warna);
        self.garis.isi(garis);
        self.baris.set_css_classes(&["sesi", kelas]);
        self.colokan.set_css_classes(&["colok", kelas]);
    }
}
