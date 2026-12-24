//! Olah log satu sesi PengVIn yang sudah selesai.

use crate::{dasar::*, model::*, petunjuk::{momen_patah, pesan_kernel, rangkum}};
use jiff::{Timestamp, ToSpan, civil::DateTime};
use serde_json::{Map, Value, json};
use std::{collections::{HashMap, VecDeque}, fs::{self, File}, io::{BufRead, BufReader}, path::Path, time::UNIX_EPOCH};

type Hasil<T> = Result<T, Box<dyn std::error::Error>>;

/// Ambang di mana frame dianggap adegan 3D, bukan menu atau layar loading.
const GPU_MS_GAMEPLAY: f64 = 10.0;

pub fn ringkas(potongan: &[Potong], sensor: &[Sampel]) -> Ringkas {
    let fps: Vec<f64> = potongan.iter().map(|p| p.fps).collect();
    let jeda: Vec<f64> = potongan.iter().filter_map(|p| p.jeda).collect();
    let layar: Vec<f64> = potongan.iter().filter_map(|p| p.layar).collect();
    let kolom = |f: fn(&Sampel) -> f64| sensor.iter().map(f).filter(|x| *x != 0.0).collect::<Vec<_>>();
    let puncak = |f| maks(kolom(f));
    let tengah = |f| median(&kolom(f)).map(|x| bulat(x, 0));
    let satu = |x: Option<f64>| x.map(|x| bulat(x, 1));
    let bagian = |batas: f64| (!jeda.is_empty()).then(|| bulat(100.0 * jeda.iter().filter(|j| **j > batas).count() as f64 / jeda.len() as f64, 1));
    Ringkas {
        menit: bulat(fps.len() as f64 * 5.0 / 60.0, 1),
        fps: satu(median(&fps)),
        fps_rata: (!fps.is_empty()).then(|| bulat(fps.iter().sum::<f64>() / fps.len() as f64, 1)),
        fps_rendah: satu(persentil(&fps, 0.05)),
        layar: satu(median(&layar).or_else(|| median(&fps))),
        patah: bagian(50.0),
        patah_parah: bagian(100.0),
        jeda_maks: maks(jeda.iter().copied()).map(|x| bulat(x, 0)),
        cpu: tengah(|r| r.cpu_c),
        cpu_maks: puncak(|r| r.cpu_c),
        hotspot_maks: puncak(|r| r.hotspot_c),
        edge_maks: maks(sensor.iter().filter_map(|r| r.gpu_c)),
        vram_maks: puncak(|r| r.vram_mb),
        ram_maks: puncak(|r| r.ram_game_mb),
        kipas: tengah(|r| r.kipas),
        swap_maks: puncak(|r| r.swap_mb),
        nvme_maks: puncak(|r| r.nvme_c),
    }
}

/// Susun `Sesi` dari potongan dan sensor yang sudah terkumpul.
#[allow(clippy::too_many_arguments)]
pub fn susun(id: String, port: &str, versi: Option<String>, (mulai, selesai): (DateTime, DateTime), pemain: Option<String>,
             setting: Map<String, Value>, diubah: Vec<String>, potongan: Vec<Potong>, sensor: Vec<Sampel>,
             kern: &[crate::petunjuk::Pesan], mut kejadian: Vec<Kejadian>) -> Sesi {
    let menit = |t| bulat(detik(t, mulai) / 60.0, 2);
    kejadian.extend(rangkum(&sensor, kern));
    let penuh = |t: DateTime| t.with().subsec_nanosecond(0).build().unwrap_or(t);
    Sesi {
        ringkas: ringkas(&potongan, &sensor),
        momen: momen_patah(&potongan, &sensor, kern, mulai),
        potongan: potongan.iter().map(|p| Titik(menit(p.t), bulat(p.fps, 1), p.jeda, p.layar.map(|x| bulat(x, 1)))).collect(),
        sensor: sensor.iter().map(|r| TitikSensor(menit(r.t), r.cpu_c, r.hotspot_c, r.gpu_persen, r.ram_game_mb, r.vram_mb, r.kipas, r.cpu_persen, r.cpu_mhz, r.gpu_w)).collect(),
        id, port: port.into(), versi, mulai: penuh(mulai), selesai: penuh(selesai), pemain, setting, diubah, kejadian,
    }
}

/// Catatan sensor yang jatuh di dalam sesi.
pub fn sensor_untuk(folder: &Path, mulai: DateTime, selesai: DateTime) -> Vec<Sampel> {
    let mut hasil = vec![];
    for f in isi_folder(folder) {
        let Some(mut hari) = nama(&f).get(..10).filter(|_| nama(&f).ends_with(".csv")).and_then(|s| s.parse::<jiff::civil::Date>().ok()) else { continue };
        if hari > selesai.date() || hari < mulai.date() - 1.day() {
            continue;
        }
        let isi = fs::read_to_string(&f).unwrap_or_default();
        let mut baris = isi.lines();
        let kolom: HashMap<&str, usize> = baris.next().unwrap_or_default().split(',').enumerate().map(|(i, k)| (k, i)).collect();
        let mut lalu: Option<DateTime> = None;
        for l in baris {
            let v: Vec<&str> = l.split(',').collect();
            let ambil = |k: &str| kolom.get(k).and_then(|i| v.get(*i)).and_then(|x| x.parse::<f64>().ok()).unwrap_or(0.0);
            let Some(j) = kolom.get("waktu").and_then(|i| v.get(*i)).and_then(|x| x.parse::<jiff::civil::Time>().ok()) else { continue };
            let mut t = hari.to_datetime(j);
            if lalu.is_some_and(|x| t < x) {
                hari += 1.day(); // lewat tengah malam
                t = hari.to_datetime(j);
            }
            lalu = Some(t);
            if t < mulai || t > selesai || ambil("ram_game_mb") <= 2000.0 {
                continue;
            }
            hasil.push(Sampel {
                t, ram_game_mb: ambil("ram_game_mb"), swap_mb: ambil("swap_mb"), vram_mb: ambil("vram_mb"), gpu_persen: ambil("gpu_persen"),
                gpu_c: Some(ambil("gpu_c")).filter(|c| *c > 0.0), hotspot_c: ambil("hotspot_c"), gpu_w: ambil("gpu_w"), cpu_c: ambil("cpu_c"), cpu_mhz: ambil("cpu_mhz_max"),
                kipas: ambil("kipas_cpu_rpm"), cpu_persen: ambil("cpu_persen"), nvme_c: ambil("nvme_c"),
                io_tunggu: ambil("io_tunggu"), swap_masuk: ambil("swap_masuk_mb"),
            });
        }
    }
    hasil
}

/// Playthrough yang menyimpan save selama sesi.
fn pemain(saves: &Path, mulai: DateTime, selesai: DateTime) -> Option<String> {
    let (mut terakhir, mut antre) = (None::<(DateTime, String)>, vec![saves.to_path_buf()]);
    while let Some(d) = antre.pop() {
        for p in isi_folder(&d) {
            let Ok(meta) = fs::symlink_metadata(&p) else { continue };
            if meta.is_dir() {
                antre.push(p);
                continue;
            }
            if nama(&p) != "manifest" || !p.ancestors().nth(2).is_some_and(|x| nama(x).starts_with("SARC")) {
                continue;
            }
            let Some(d) = meta.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()) else { continue };
            let Some(t) = Timestamp::new(d.as_secs() as i64, 0).ok().map(lokal) else { continue };
            if t < mulai || t > selesai + 1.minute() || terakhir.as_ref().is_some_and(|x| x.0 >= t) {
                continue;
            }
            let mut bagian = p.iter().filter_map(|x| x.to_str());
            let siapa = bagian.by_ref().find(|x| x.ends_with(".playthroughs")).and_then(|_| bagian.next()).unwrap_or("Main");
            terakhir = Some((t, siapa.to_string()));
        }
    }
    terakhir.map(|x| x.1)
}

/// None kalau game masih jalan.
pub fn olah(js: &Path, lok: &Lokasi) -> Hasil<Option<Sesi>> {
    let j: Value = serde_json::from_str(&fs::read_to_string(js)?)?;
    let waktu = |k: &str| j[k].as_str().and_then(|s| s.parse::<Timestamp>().ok()).map(lokal);
    let Some(selesai) = waktu("ended") else { return Ok(None) };
    let mulai = waktu("started").ok_or("The log has no start time.")?;
    let (d, g) = (&j["settings"]["display"], &j["settings"]["graphics"]);

    let (mut menu, mut ada_fps, mut render) = (true, false, None);
    let mut tepi: VecDeque<DateTime> = VecDeque::new();
    let mut potongan: Vec<Potong> = vec![];
    let mut jeda: Vec<(DateTime, f64, f64)> = vec![];
    let mut ubah: Vec<(String, String)> = vec![];
    let mut baca = BufReader::new(File::open(js.with_extension("log"))?);
    let mut mentah = vec![];
    while { mentah.clear(); baca.read_until(b'\n', &mut mentah)? > 0 } {
        let l = String::from_utf8_lossy(&mentah);
        let l = polos(l.trim_end());
        if !l.starts_with("20") {
            continue;
        }
        let dekat = |tepi: &VecDeque<DateTime>, t, batas: f64| tepi.iter().any(|x| (0.0..=batas).contains(&detik(t, *x)));
        if l.contains(r#"event="frontend_menu""#) {
            menu = l.contains("in_menu=true");
            tepi.extend(waktu_log(&l));
            if tepi.len() > 4 {
                tepi.pop_front();
            }
        } else if l.contains("title frame GPU work") {
            ada_fps = true;
            let (Some(t), Some(n), Some(ms)) = (waktu_log(&l), angka(&l, "frames"), angka(&l, "gpu_busy_per_frame_ms")) else { continue };
            if !menu && ms >= GPU_MS_GAMEPLAY && !dekat(&tepi, t, 6.0) {
                potongan.push(Potong { t, fps: n / 5.0, jeda: None, layar: None });
            }
        } else if l.contains("last 5 s of paced presents") {
            let (Some(t), Some(ms)) = (waktu_log(&l), jeda_terlama(&l)) else { continue };
            // Banyak frame tanpa frame gen (plain): loading atau cutscene.
            let biasa = angka(&l, "generated").unwrap_or(0.0) > 50.0 && angka(&l, "plain").unwrap_or(99.0) <= 5.0;
            if !menu && biasa && ms > 0.0 && ms < JEDA_TIDUR && !dekat(&tepi, t, 11.0) {
                jeda.push((t, ms, angka(&l, "presents").unwrap_or(0.0) / 5.0));
            }
        } else if let Some((_, u)) = l.split_once("Setting changed: ") {
            let (k, v) = u.trim().split_once(" = ").unwrap_or((u.trim(), ""));
            match ubah.iter_mut().find(|x| x.0 == k) {
                Some(x) => x.1 = v.into(),
                None => ubah.push((k.into(), v.into())),
            }
        } else if l.contains("an upscaler context on AMD") {
            render = l.split_once("render=[").and_then(|x| x.1.split_once(']')).map(|x| x.0.replace(", ", "x")).or(render);
        }
    }
    if !ada_fps && detik(selesai, mulai) > 600.0 {
        return Err("There are no fps lines in the log. The PengVIn log format may have changed.".into());
    }
    pasangkan(&mut potongan, &jeda);

    let kern = fs::read(js.with_extension("kernel.log")).unwrap_or_default();
    let kern: Vec<_> = pesan_kernel(String::from_utf8_lossy(&kern).lines(), mulai.year()).into_iter().filter(|e| e.t >= mulai && e.t <= selesai).collect();
    let mut kejadian = vec![];
    let kode = j["exit_code"].as_i64().unwrap_or(0);
    if kode != 0 || j["outcome"] != "exited" {
        kejadian.push(Kejadian { id: "keluar".into(), tingkat: Tingkat::Merah, teks: "The game closed abnormally".into(), rinci: format!("{}, code {kode}", j["outcome"].as_str().unwrap_or("unknown reason")) });
    }
    let mut batas = d["frame_interval"].as_f64().filter(|x| *x > 0.0).map(|x| (1000.0 / x).round() as i64);
    if let Some(i) = ubah.iter().position(|x| x.0 == "Frame Rate Limit") {
        batas = ubah.remove(i).1.strip_suffix(" FPS").and_then(|x| x.parse().ok()).or(batas);
    }
    let setting = json!({
        "Preset": g["preset"], "Upscaler": d["upscaler"], "Kualitas FSR": d["upscaler_quality"], "Resolusi render": render,
        "Output": d["output"], "Batas fps": batas, "Frame gen": d["frame_generation"], "Ray tracing": d["ray_tracing"],
        "RT bayangan matahari": g["rt_directional_shadows"], "RT bayangan lampu": g["rt_local_shadows"],
        "Global illumination": g["global_illumination_quality"], "Refleksi": g["reflection_quality"],
        "Bayangan matahari": g["sun_shadow_quality"], "Bayangan lampu": g["local_shadow_quality"], "Tekstur": d["texture_detail"],
        "Jarak detail": g["lod_scale"], "Sharpening": d["fsr_sharpness"], "Motion blur": g["motion_blur"], "Fast shaders": d["fast_shaders"],
    });
    let Value::Object(setting) = setting else { unreachable!() };
    Ok(Some(susun(
        js.file_stem().and_then(|s| s.to_str()).unwrap_or_default().into(), "PengVIn", j["commit"].as_str().map(Into::into), (mulai, selesai),
        pemain(&lok.saves, mulai, selesai), setting, ubah.iter().map(|(a, b)| format!("{a} = {b}")).collect(),
        potongan, sensor_untuk(&lok.sensor(), mulai, selesai), &kern, kejadian,
    )))
}

/// Baris fps dan baris jeda ditulis bergantian tiap 5 detik: pasangkan yang paling dekat.
fn pasangkan(potongan: &mut [Potong], jeda: &[(DateTime, f64, f64)]) {
    let mut i = 0;
    for &(t, ms, layar) in jeda {
        while i < potongan.len() && detik(potongan[i].t, t) < -6.0 {
            i += 1;
        }
        let akhir = (i + 4).min(potongan.len());
        let jarak = |p: &Potong| detik(p.t, t).abs();
        if let Some(p) = potongan[i..akhir].iter_mut().filter(|p| p.jeda.is_none() && jarak(p) <= 6.0).min_by(|a, b| jarak(a).total_cmp(&jarak(b))) {
            (p.jeda, p.layar) = (Some(ms), Some(layar));
        }
    }
}
