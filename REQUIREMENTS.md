# Catatan GTA: requirements v1.0

Status: disetujui 23 Desember 2026, sedang diuji

## 1. Masalah

1. Overlay bawaan port (misalnya Vodka) besar dan menutupi health bar di kiri atas.
2. Waktu game bermasalah, penyebabnya tidak kelihatan. Monitor kedua ada, tapi cuma dipakai untuk membuka Claude.
3. Rangkuman sesi (fps, stutter, suhu) harus diminta manual setiap selesai main.
4. Sulit membandingkan hasil antar port dan antar perubahan setting grafis.

## 2. Pemakai dan perangkat

- Pemakai: aku dan adikku, di satu PC yang sama.
- Monitor game: DP-3, 2560x1440, 165 Hz.
- Monitor pemantau: HDMI-A-1, 1920x1080, 75 Hz.
- Sistem: CachyOS KDE Wayland. Port utama PengVIn; data Vodka berasal dari Windows.
- GTA jalan di borderless window. Sambil main, monitor kedua kadang dipakai untuk chat dengan Claude.

## 3. Fitur

Prioritas: **W** wajib di v1.0, **S** sebaiknya ada, **N** nanti.

### A. Monitor di layar kedua

| ID | Kebutuhan | Prioritas |
|---|---|---|
| A1 | Layar penuh di monitor kedua, semua angka utama muat di 1920x1080 tanpa scroll dan terbaca dari posisi main | W |
| A2 | Terbuka sendiri di monitor kedua waktu GTA jalan, tanpa mengambil fokus dari game | W |
| A3 | Tidak menggambar apa pun di atas game | W |
| A4 | Game: fps asli, fps di layar, jeda terlama, status menu | W |
| A5 | CPU: beban total dan per core, clock, suhu, RPM kipas | W |
| A6 | GPU: beban, clock, suhu edge/hotspot/memori, daya, kipas, VRAM | W |
| A7 | RAM: terpakai total, dipakai game, swap, suhu tiap keping | W |
| A8 | Disk: baca/tulis per SSD, suhu NVMe, sisa ruang | W |
| A9 | Jaringan: kecepatan, status, dan suhu LAN | S |
| A10 | Grafik 5 menit terakhir untuk fps, suhu, dan beban | W |
| A11 | Bisa dimatikan supaya tidak terbuka otomatis | S |
| A12 | Mode ringkas: strip 420 piksel di pinggir kiri, jendela lain seperti Claude menyesuaikan di sebelahnya | W |
| A13 | Bisa dikecilkan atau ditutup kapan saja, pencatatan tetap jalan, dan hasil tetap muncul setelah main | W |

### B. Petunjuk masalah

Panel ini menampilkan gejala yang terukur dan waktunya. Kalau penyebabnya belum pasti, tulisannya "kemungkinan".

| ID | Masalah | Tanda yang dipakai | Prioritas |
|---|---|---|---|
| B1 | CPU kepanasan (pernah 95 °C) | kuning mulai 90 °C, merah mulai 95 °C, ditambah clock turun | W |
| B2 | RAM bocor (Vodka pernah sampai 24 GB lalu fps jatuh ke 13–16) | RAM game naik terus, atau sistem mulai memakai swap | W |
| B3 | VRAM hampir penuh | mulai 11,5 dari 12 GB | W |
| B4 | GPU mentok | beban 95% ke atas bersamaan dengan fps turun | W |
| B5 | LAN hang (54 kali di sesi 23 Desember) | pesan kernel r8169 | W |
| B6 | SSD Samsung reset SATA (sekarang berisi CachyOS) | pesan kernel ATA | W |
| B7 | Disk lambat atau tersendat | waktu tunggu I/O naik bersamaan dengan jeda gambar | S |
| B8 | DualSense atau perangkat USB putus | pesan kernel USB | S |
| B9 | Error hardware (RAM pernah gagal di 6000) | pesan MCE kernel; aplikasi tidak bisa menguji RAM | S |
| B10 | GPU hang atau reset | pesan kernel amdgpu | W |

### C. Hasil otomatis setelah main

| ID | Kebutuhan | Prioritas |
|---|---|---|
| C1 | Setelah game ditutup, halaman hasil langsung muncul di monitor kedua | W |
| C2 | Isi: lama main, fps rata-rata dan median, 5% terendah, fps di layar, persen waktu patah, jeda terlama, suhu, RAM, VRAM | W |
| C3 | Dibandingkan dengan sesi terakhir yang memenuhi aturan di bagian 4 | W |
| C4 | Kesimpulan satu kalimat: lebih baik, kurang lebih sama, campur, atau lebih buruk, beserta alasannya | W |
| C5 | Daftar kejadian: jam patah terparah dan masalah dari bagian B yang terjadi saat itu | W |
| C6 | Kolom catatan rasa main, misalnya "masih ghosting" | S |
| C7 | Tersimpan sendiri tanpa menekan apa pun | W |

### D. Perbandingan

| ID | Kebutuhan | Prioritas |
|---|---|---|
| D1 | Bandingkan dua sesi mana pun, termasuk beda port | W |
| D2 | Tampilkan hanya setting yang berubah | W |
| D3 | Saring per pemain, port, dan preset | W |
| D4 | Rangkuman per kombinasi setting dari semua sesi yang cukup lama | S |
| D5 | Tandai satu sesi sebagai patokan | S |
| D6 | Ambil log Vodka dari partisi Windows secara otomatis, hanya baca | S |
| D7 | Dukungan port lain | N |

### Tidak dikerjakan

- Overlay di atas game.
- Mengubah setting, save, atau file game.
- Mengirim data ke internet.

## 4. Aturan perbandingan

Dihitung dari 7 sesi yang sudah ada dengan mengambil potongan berdurasi N menit dan membandingkannya dengan sesi utuh:

| Durasi | Median fps meleset paling jauh | 90% potongan meleset kurang dari |
|---|---|---|
| 5 menit | 8,9 | 2,2 |
| 10 menit | 8,3 | 1,8 |
| **15 menit** | **2,5** | **1,6** |
| 30 menit | 1,5 | 1,2 |

- Pembanding otomatis: sesi terakhir dengan **minimal 15 menit gameplay**. Menu dan loading tidak dihitung.
- Diutamakan pemain yang sama. Kalau tidak ada, pakai sesi pemain lain dan beri keterangan.
- Sesi di bawah 15 menit tetap dicatat, tapi tidak diberi kesimpulan dan tidak jadi pembanding otomatis.
- Selisih yang dianggap nyata: median fps lebih dari 2, 5% terendah lebih dari 6, waktu patah lebih dari 11 poin. Di bawah itu ditulis "kurang lebih sama".
- "Patah" berarti jendela 5 detik yang punya jeda di atas 50 ms.
- Angka ini ditinjau lagi setelah ada 10 sesi PengVIn berdurasi minimal 15 menit.

## 5. Batasan

- Pencatat memakai kurang dari 1% total CPU, dan fps dengan atau tanpa aplikasi tidak berbeda nyata.
- Ditulis dengan Rust, tampilannya GTK4 biasa, tanpa Chromium atau webview.
- Tampilan digambar dengan CPU supaya GPU tetap untuk game.
- Gaya tampilan: satu kartu per komponen, tiap komponen punya warna dan grafik sendiri. Acuannya Mission Center dan HardwareVisualizer, halaman hasil dari CapFrameX.
- Berjalan tanpa izin admin. Mode ringkas butuh paket `gtk4-layer-shell` dari repo distro.
- Tidak menulis ke partisi NTFS, folder save, atau config PengVIn.
- Kalau aplikasi atau pencatatnya mati, game tidak terpengaruh.
- Kalau format log berubah setelah update port, aplikasi memberi tahu, bukan diam-diam menampilkan angka kosong.

Yang tidak bisa dibaca tanpa admin: daya CPU (watt) dan suhu SSD Samsung.

## 6. Data dan GitHub

- Masuk repo: kode, dokumen, dan contoh data buatan.
- Tetap di PC: sesi asli, data sensor, nama pemain, dan log.
- Repo privat dulu. Dijadikan publik setelah bagian 7 terpenuhi.

## 7. Kriteria selesai v1.0

1. Semua kebutuhan **W** berfungsi di sesi GTA sungguhan, minimal satu sesi olehku dan satu oleh adikku.
2. Halaman hasil muncul paling lama 30 detik setelah game ditutup.
3. Angka hasil cocok dengan hitungan manual dari log yang sama.
4. Monitor kedua terbuka tanpa game kehilangan fokus.
5. Pemakaian CPU pencatat dan perbandingan fps di bagian 5 sudah diukur.

## 8. Hasil uji

Sudah diuji di GTA sungguhan (23 Desember, borderless, sesi sedang berjalan):

- Layar kedua terbuka dalam mode ringkas tanpa mengambil fokus dari GTA.
- Jendela Claude otomatis menyempit ke sebelah strip (x=420, lebar 1500).
- Beban: pencatat 0,35% dan strip 0,26% dari satu core, RAM 9 MB dan 59 MB.
- Lama main tetap benar walau pencatat baru dijalankan di tengah sesi.
- Tampilan bisa di-update di tengah sesi tanpa memotong pencatatan.
- Hasil siap 5 detik setelah GTA ditutup.
- Median fps cocok dengan hitungan ulang dari log (28,6). 5% terendah 23,8, hitungan ulang 24,0.

Sudah diuji, tapi baru dengan game tiruan atau layar virtual:

- Layar penuh tidak mengambil fokus. Butuh aturan jendela KDE, dipasang oleh `pasang.sh`.
- Hasil tetap muncul walau layar kedua sedang dikecilkan.
- Angka 10 sesi lama sama dengan hitungan versi Python.

Belum diuji:

- Fokus game waktu layar penuh terbuka di monitor asli.
- Satu sesi oleh adikku.
- Pengaruh ke fps, butuh satu sesi penuh tanpa compile.

## 9. Urutan pengerjaan

1. Monitor layar kedua (A) dan pembuktian bagian 8.
2. Hasil otomatis dan aturan perbandingan (C, bagian 4).
3. Petunjuk masalah (B).
4. Filter dan sisa perbandingan (D).
5. Uji di sesi sungguhan, lalu GitHub.
