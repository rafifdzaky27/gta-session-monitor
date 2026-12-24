# Catatan GTA

Monitors and records GTA VI sessions on Linux, for the PengVIn and Vodka ports. It runs on a second monitor, so nothing is drawn over the game.

![The second monitor while playing, with sample data](docs/monitor.png)

- While you play: real and on-screen fps, CPU, GPU, RAM, VRAM, SSD, LAN, and any problem happening right now, each placed on the part of the PC it belongs to.
- The CPU and GPU turn to heat colours once they pass 85 °C. You can also switch the heat view off, or keep it on all the time.
- Full screen, or a 420 pixel strip on the left edge.
- After the game closes, the results appear on their own, compared with an earlier session.
- The main app holds every session. Plug any two into the PC to compare them, or see averages by setting.

## Install

You need Rust, GTK 4.20 or newer, and `gtk4-layer-shell` for the strip. It has only been tried on CachyOS with KDE Plasma on Wayland and an AMD GPU.

```sh
./pasang.sh
```

To uninstall, run `./pasang.sh --copot`. Your recorded sessions are kept.

## Data

Everything is stored in `~/.local/share/catatan-gta` and never sent anywhere.

The requirements and test results are in [REQUIREMENTS.md](REQUIREMENTS.md). The interface uses the [Overpass](https://github.com/RedHatOfficial/Overpass) typeface, included under the [SIL Open Font License](aset/font/OFL.txt).
