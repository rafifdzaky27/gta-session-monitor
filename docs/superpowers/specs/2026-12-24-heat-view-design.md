# Heat view interface: decisions

Status: approved on 24 December 2026.

The full design is in `desain/PANDUAN.md` (kept locally, not in the repository). This file only holds what was decided afterwards. Where the two differ, this file applies.

## Goal

The second monitor shows the PC, and every number sits on its part. Whatever is hot or in trouble is visible before its number is read, without touching the mouse while playing.

## Heat view

Section 2b of the guide considered A (buttons), B (dragging with the mouse), and C (automatic). The choice is **C as the default, plus the buttons from A**. B is not built, because it needs the mouse while the player is busy playing.

- Four choices: Auto, Off, PC only, All. Stored in `Pengguna`, Auto by default, and shared with the strip.
- Auto: the CPU or GPU switches to heat colours from 85 °C and returns to the photo below 82 °C.
- The temperature scale only shows while heat colours are on screen.
- The results page always uses heat colours.

## Fan lights

The blue light in the photo becomes a rainbow on both PCs, because the real fans are rainbow.

- The colours run left to right on the top fans, then top to bottom on the front fans.
- A rainbow also contains red, orange, and yellow, which mean heat here. In Auto it therefore dims while any part is hot.
- In Off the rainbow never dims.
- The rainbow does not move. The picture is drawn by the CPU, and animating it would break the load limit in REQUIREMENTS section 5.
- `heat.rs` keeps two ready-made photos, bright and dim, so `render` does not get heavier.

## Way of working

- Branch `tampilan-baru`, following the stages in `desain/PROMPT.md` without stopping between them.
- No pushing, no commits to `main`, and no running `pasang.sh` without permission.
- Built on a laptop with one monitor and no GTA. The interface is checked with sample data through the `foto` feature, which therefore has to work with one monitor.

## To test on the PC

- The game keeps focus when the second monitor opens.
- The numbers are readable from the playing position.
- CPU use of the full screen and the strip while playing.
- Reprocessing old sessions (`impor --ulang`), after backing up the `sesi` folder.
