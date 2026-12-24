# Catatan GTA: requirements v1.0

Status: approved on 23 December 2026, being tested

## 1. Problem

1. The port's own overlay (Vodka's, for example) is large and covers the health bar in the top left.
2. When the game misbehaves, the cause is not visible. There is a second monitor, but it is only used to keep Claude open.
3. A session summary (fps, stutter, temperatures) has to be asked for by hand after every session.
4. It is hard to compare results between ports and between graphics settings.

## 2. Users and hardware

- Users: me and my younger sibling, on the same PC.
- Game monitor: DP-3, 2560x1440, 165 Hz.
- Second monitor: HDMI-A-1, 1920x1080, 75 Hz.
- System: CachyOS, KDE on Wayland. PengVIn is the main port; the Vodka data comes from Windows.
- GTA runs in a borderless window. While playing, the second monitor is sometimes used to chat with Claude.

## 3. Features

Priority: **M** must be in v1.0, **S** should be there, **L** later.

### A. Second monitor

| ID | Requirement | Priority |
|---|---|---|
| A1 | Full screen on the second monitor. All main numbers fit in 1920x1080 without scrolling and are readable from the playing position | M |
| A2 | Opens on the second monitor by itself when GTA starts, without taking focus from the game | M |
| A3 | Draws nothing over the game | M |
| A4 | Game: real fps, on-screen fps, longest gap, whether a menu is open | M |
| A5 | CPU: total and per-core load, clock, temperature, fan RPM | M |
| A6 | GPU: load, clock, edge/hotspot/memory temperature, power, fan, VRAM | M |
| A7 | RAM: total used, used by the game, swap, temperature of each stick | M |
| A8 | Disk: read/write per SSD, NVMe temperature, free space | M |
| A9 | Network: speed, state, and LAN temperature | S |
| A10 | Charts of the last 5 minutes for fps, temperature, and load | M |
| A11 | Opening automatically can be turned off | S |
| A12 | Strip view: 420 pixels on the left edge, and other windows such as Claude make room beside it | M |
| A13 | Can be minimised or closed at any time. Recording continues, and the results still appear after playing | M |

### B. Problem hints

This part shows measured symptoms and when they happened. If the cause is not certain, the text says "may be".

| ID | Problem | Signal used | Priority |
|---|---|---|---|
| B1 | CPU overheating (has reached 95 °C) | yellow from 90 °C, red from 95 °C, plus a falling clock | M |
| B2 | RAM leak (Vodka once reached 24 GB, then fps fell to 13–16) | the game's RAM keeps growing, or the system starts to swap | M |
| B3 | VRAM almost full | from 11.5 of 12 GB | M |
| B4 | GPU at its limit | load of 95% or more while fps drops | M |
| B5 | LAN hang (54 times in the 23 December session) | r8169 kernel messages | M |
| B6 | Samsung SSD SATA reset (it now holds CachyOS) | ATA kernel messages | M |
| B7 | Slow or stalling disk | I/O wait rises together with frame gaps | S |
| B8 | DualSense or another USB device disconnects | USB kernel messages | S |
| B9 | Hardware error (the RAM once failed at 6000) | MCE kernel messages; the app cannot test RAM | S |
| B10 | GPU hang or reset | amdgpu kernel messages | M |

### C. Automatic results after playing

| ID | Requirement | Priority |
|---|---|---|
| C1 | The results page appears on the second monitor right after the game closes | M |
| C2 | Contents: play time, average and median fps, lowest 5%, on-screen fps, time spent hitching, longest gap, temperatures, RAM, VRAM | M |
| C3 | Compared with the last session that meets the rules in section 4 | M |
| C4 | A one-sentence verdict: better, about the same, mixed, or worse, with the reason | M |
| C5 | List of events: when the worst hitches happened, and any problem from part B at that moment | M |
| C6 | A note about how it felt, such as "still ghosting" | S |
| C7 | Saved without pressing anything | M |

### D. Comparison

| ID | Requirement | Priority |
|---|---|---|
| D1 | Compare any two sessions, including different ports | M |
| D2 | Show only the settings that changed | M |
| D3 | Filter by player, port, and preset | M |
| D4 | Summary per combination of settings, from every session that is long enough | S |
| D5 | Mark one session as the baseline | S |
| D6 | Fetch Vodka logs from the Windows partition automatically, read only | S |
| D7 | Support for other ports | L |

### Out of scope

- An overlay on top of the game.
- Changing the game's settings, saves, or files.
- Sending data to the internet.

## 4. Comparison rules

Calculated from the 7 sessions available at the time, by taking N-minute pieces and comparing them with the whole session:

| Length | Largest error in median fps | 90% of pieces are off by less than |
|---|---|---|
| 5 minutes | 8.9 | 2.2 |
| 10 minutes | 8.3 | 1.8 |
| **15 minutes** | **2.5** | **1.6** |
| 30 minutes | 1.5 | 1.2 |

- Automatic comparison: the last session with **at least 15 minutes of gameplay**. Menus and loading do not count.
- The same player is preferred. If there is none, another player's session is used and labelled as such.
- Sessions under 15 minutes are still recorded, but get no verdict and are never picked automatically.
- A difference counts as real when median fps differs by more than 2, the lowest 5% by more than 6, or hitching time by more than 11 points. Anything below that is "about the same".
- "Hitching" means a 5-second window with a gap above 50 ms.
- These numbers will be reviewed after 10 PengVIn sessions of at least 15 minutes.

## 5. Constraints

- The recorder uses less than 1% of the whole CPU, and fps with and without the app shows no real difference.
- Written in Rust with plain GTK4, without Chromium or a webview.
- The interface is drawn by the CPU, so the GPU stays free for the game.
- Visual style: the second monitor shows the PC as seen by a heat camera. Every number and problem sits on its own part: the CPU temperature on the CPU cooler, a LAN problem at the LAN port. A part's colour is its temperature, not decoration, so whatever is hot or in trouble is visible before its number is read. In the main app every session has a cable, and the two sessions plugged into the PC are compared. The decisions behind this are in [the heat view design](docs/superpowers/specs/2026-12-24-heat-view-design.md).
- Runs without admin rights. The strip needs the `gtk4-layer-shell` package from the distribution's repository.
- Never writes to the NTFS partition, the save folder, or the PengVIn config.
- If the app or the recorder dies, the game is not affected.
- If a port update changes the log format, the app says so instead of silently showing empty numbers.

Not readable without admin rights: CPU power (watts) and the Samsung SSD's temperature.

## 6. Data and GitHub

- In the repository: code, documents, and made-up sample data.
- Stays on the PC: real sessions, sensor data, player names, logs, and the owner's own PC photo.
- The repository starts private. It becomes public once section 7 is met.

## 7. Done criteria for v1.0

1. Every **M** requirement works in a real GTA session, at least one played by me and one by my sibling.
2. The results page appears at most 30 seconds after the game closes.
3. The results match a manual calculation from the same log.
4. The second monitor opens without the game losing focus.
5. The recorder's CPU use and the fps comparison in section 5 have been measured.

## 8. Test results

Tested in real GTA (23 December, borderless, during a session, with the previous interface):

- The second monitor opens as a strip without taking focus from GTA.
- The Claude window automatically narrows to fit beside the strip (x=420, width 1500).
- Load: recorder 0.35% and strip 0.26% of one core, using 9 MB and 59 MB of RAM.
- Play time stays correct even when the recorder starts in the middle of a session.
- The interface can be updated during a session without interrupting the recording.
- Results are ready 5 seconds after GTA closes.
- Median fps matches a recalculation from the log (28.6). Lowest 5% is 23.8, recalculated 24.0.

Tested, but only with a fake game or a virtual display:

- Full screen does not take focus. This needs a KDE window rule, installed by `pasang.sh`.
- Results still appear while the second monitor is minimised.
- The numbers for 10 old sessions match the Python version's.
- Every screen of the new interface matches its design, checked with sample data.

Not tested yet:

- The new interface in a real session: game focus, readability from the playing position, and CPU use of the full screen and the strip.
- Game focus when the full screen opens on the real monitor.
- One session played by my sibling.
- The effect on fps, which needs a full session with nothing compiling.

## 9. Order of work

1. Second monitor (A) and the tests in section 8.
2. Automatic results and comparison rules (C, section 4).
3. Problem hints (B).
4. Filters and the rest of the comparison features (D).
5. Tests in real sessions, then GitHub.
