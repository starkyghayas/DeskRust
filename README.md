# DeskRust

Native Rust keyboard window manager for Windows 10 and 11 x64.
Windows remains responsible for composition. DeskRust sleeps in the Windows
message loop between events. It adds a process and has no measured RAM
savings. It does not replace or modify dwm.exe.

## Install and use

Download the unsigned setup.exe from GitHub Releases into a clean folder,
verify its SHA-256 against SHA256SUMS, run it and open DeskRust from Start.
Alternatively run the portable deskrust.exe. Click OK to enable shortcuts.

Hold **Ctrl + Alt** and press a key from the table.

| Key | Active window action |
| --- | --- |
| 1 / 2 | Left / right half |
| 3 / 4 / 5 | Left / middle / right third |
| 6 / 7 | Top left / right quarter |
| 8 / 9 | Bottom left / right quarter |
| M / R | Maximize / restore from maximized |
| T | Toggle always on top |
| 0 / C | Center at two-thirds size / current size |
| U / N | Undo last layout on same window / minimize |
| A / H | Toggle snap motion for this session / help |
| P | Toggle one live DWM thumbnail (bottom right) |
| X | Exit DeskRust |

Snapping uses the current monitor's work area. Borderless, fixed-size,
elevated or minimum-size constrained windows may ignore some actions.
Busy keys try Ctrl + Alt + Shift instead. The help dialog lists exceptions. Keys busy on both combinations are skipped. Toggle pinned windows back before
exiting if desired. Exit before updating or removing via Windows Settings.
Select instant snapping and optional sign-in startup in setup. DeskRust respects the Windows client animation preference. Use --quiet to skip help and --instant to skip animated moves. Close thumbnails with P to release resources. Protected content may appear blank.

Windows handles composition, virtual desktops, task switching, system effects, HDR and frame scheduling. DeskRust does not provide a separate compositor or settings dashboard. See [Microsoft on mandatory composition](https://github.com/MicrosoftDocs/win32/blob/docs/desktop-src/w8cookbook/desktop-window-manager-is-always-on.md) and [live thumbnails](https://github.com/MicrosoftDocs/win32/blob/docs/desktop-src/dwm/thumbnail-ovw.md).

## Build

With stable Rust (edition 2024), MinGW-w64 and NSIS 3 on Linux:

```sh
rustup target add x86_64-pc-windows-gnu
cargo test --locked
cargo build --locked --release --target x86_64-pc-windows-gnu
makensis setup.nsi
```

The installer is target/setup.exe. On Windows use cargo run --release --locked
for local development. Smoke test with two Notepad windows on separate
monitors, check each layout, toggle pin twice, exit and verify shortcuts stop.
