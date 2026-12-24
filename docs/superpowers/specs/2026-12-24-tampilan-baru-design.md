# Tampilan baru: keputusan

Status: disetujui 24 Desember 2026.

Desain lengkapnya ada di `desain/PANDUAN.md` (lokal, tidak masuk repo). Berkas ini hanya berisi hal yang diputuskan setelahnya. Kalau berbeda dengan panduan, berkas ini yang berlaku.

## Tujuan

Layar kedua menampilkan PC, dan tiap angka menempel di komponennya. Yang panas atau bermasalah kelihatan sebelum angkanya dibaca, tanpa menyentuh mouse waktu main.

## Tampilan panas

Yang dipertimbangkan di panduan bagian 2b: A (tombol), B (ditarik dengan mouse), C (otomatis). Yang dipilih: **C sebagai bawaan, ditambah tombol dari A**. B tidak dibuat karena butuh mouse, padahal pemakainya sedang main.

- Empat pilihan: Auto, Off, PC only, All. Tersimpan di `Pengguna`, bawaannya Auto, berlaku juga di strip.
- Auto: CPU atau GPU berubah ke warna panas mulai 85 °C, kembali ke foto di bawah 82 °C.
- Skala suhu hanya tampil kalau ada warna panas di layar.
- Halaman hasil selalu memakai warna panas.

## Lampu kipas

Cahaya biru di foto diganti rainbow, di kedua PC, karena kipas aslinya rainbow.

- Warnanya urut dari kiri ke kanan di kipas atas, lalu dari atas ke bawah di kipas depan.
- Rainbow juga berisi merah, oranye, dan kuning, yang di sini berarti panas. Karena itu di Auto rainbow meredup selama ada bagian yang panas.
- Di Off rainbow tidak pernah meredup.
- Rainbow tidak bergerak. Gambar dihitung dengan CPU, dan animasi melanggar batas beban di REQUIREMENTS bagian 5.
- `heat.rs` menyimpan dua foto siap pakai, terang dan redup, jadi `render` tidak bertambah berat.

## Cara kerja

- Branch `tampilan-baru`, satu commit per tahap di `desain/PROMPT.md`, tanpa berhenti di tiap tahap.
- Tidak push, tidak commit ke `main`, dan tidak menjalankan `pasang.sh` tanpa izin.
- Dikerjakan di laptop dengan satu monitor dan tanpa GTA. Tampilannya diperiksa dengan data contoh lewat fitur `foto`, yang karena itu juga harus jalan di satu monitor.

## Harus diuji di PC

- Fokus game tidak hilang waktu layar kedua terbuka.
- Angka terbaca dari posisi main.
- Pemakaian CPU layar penuh dan strip waktu main.
- Mengolah ulang sesi lama (`impor --ulang`), setelah folder `sesi` dicadangkan.
