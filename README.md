# Catatan GTA

Pemantau dan pencatat sesi GTA VI di Linux, untuk PengVIn dan Vodka. Tampilnya di monitor kedua, jadi tidak ada overlay di atas game.

![Monitor kedua waktu main, dengan data contoh](docs/monitor.png)

- Waktu main: fps asli dan di layar, CPU, GPU, RAM, VRAM, SSD, LAN, dan masalah yang sedang terjadi.
- Bisa layar penuh atau strip 420 piksel di pinggir kiri.
- Setelah game ditutup, hasilnya muncul sendiri dan dibandingkan dengan sesi sebelumnya.
- Aplikasi utamanya berisi semua sesi, perbandingan antar port, dan rata-rata per setting.

## Pasang

Butuh Rust, GTK 4.20 ke atas, dan `gtk4-layer-shell` untuk strip. Baru dicoba di CachyOS, KDE Plasma Wayland, dengan GPU AMD.

```sh
./pasang.sh
```

Lepas lagi dengan `./pasang.sh --copot`. Data sesi tidak ikut terhapus.

## Data

Semua data disimpan di `~/.local/share/catatan-gta` dan tidak dikirim ke mana pun.

Kebutuhan dan hasil ujinya ada di [REQUIREMENTS.md](REQUIREMENTS.md).
