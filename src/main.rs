#![cfg_attr(windows, windows_subsystem = "windows")]

/// Split at shared boundaries so an odd pixel never falls between tiles.
fn tile(origin: i32, length: i32, start: i32, end: i32, count: i32) -> (i32, i32) {
    let offset = length * start / count;
    (origin + offset, length * end / count - offset)
}

#[test]
fn negative_monitor() {
    assert_eq!(tile(-1921, 1921, 1, 2, 2), (-961, 961));
}
#[test]
fn complete_coverage() {
    for count in [2, 3] {
        for width in 800..4000 {
            let mut next = 0;
            for i in 0..count {
                let (x, w) = tile(0, width, i, i + 1, count);
                assert_eq!(x, next);
                next += w;
            }
            assert_eq!(next, width);
        }
    }
}
#[cfg(not(windows))]
fn main() {
    eprintln!("DeskRust requires Windows");
}

#[cfg(windows)]
fn main() {
    use std::ptr::null_mut;
    use windows_sys::Win32::{
        Graphics::Gdi::*,
        UI::{HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    };
    use windows_sys::core::w;
    let keys = b"0123456789MRTXNCAHUP";
    let mut animate = !std::env::args_os().any(|a| a == "--instant");
    let mut undo = None;
    let mut panel = None;
    // All handles are borrowed from User32 on the message thread. Output
    // structs are initialized before passing writable pointers to Win32.
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        use windows_sys::Win32::{
            Foundation::{ERROR_ALREADY_EXISTS, GetLastError},
            System::Threading::CreateMutexW,
        };
        // Keep the session-local handle open for the process lifetime.
        let instance = CreateMutexW(std::ptr::null(), 0, w!("Local\\DeskRust.Hotkeys"));
        let quiet = std::env::args_os().any(|a| a == "--quiet");
        if instance.is_null() || GetLastError() == ERROR_ALREADY_EXISTS {
            if !quiet {
                let reason = if instance.is_null() {
                    w!("Unable to initialize DeskRust.")
                } else {
                    w!(
                        "DeskRust is already running. Press Ctrl+Alt+H or Ctrl+Alt+Shift+H for shortcuts."
                    )
                };
                MessageBoxW(null_mut(), reason, w!("DeskRust"), MB_OK);
            }
            return;
        }
        let (alternate, missing) = bind(keys, |key, shift| {
            let mods = MOD_CONTROL | MOD_ALT | MOD_NOREPEAT | if shift { MOD_SHIFT } else { 0 };
            RegisterHotKey(null_mut(), key.into(), mods, key.into()) != 0
        });
        if missing.len() == keys.len() {
            if !quiet {
                MessageBoxW(
                    null_mut(),
                    w!("All shortcuts are busy. Close other DeskRust versions and try again."),
                    w!("DeskRust"),
                    MB_ICONWARNING,
                );
            }
            return;
        }
        let mut instructions = String::from(
            "Ctrl + Alt with\n\n1 / 2    Left / right half\n3 / 4 / 5    Thirds\n6 / 7 / 8 / 9    Quarters\n0    Centered two-thirds\nC    Center current size\nU    Undo last layout on same window\nN / M / R    Minimize / maximize / restore\nT    Toggle always on top\nP    Toggle live thumbnail\nA    Toggle snap animation\nH    Show help\nX    Exit DeskRust",
        );
        if !alternate.is_empty() {
            instructions.push_str(&format!(
                "\n\nUse Ctrl + Alt + Shift for these keys instead: {alternate}"
            ));
        }
        if !missing.is_empty() {
            instructions.push_str(&format!("\n\nUnavailable keys: {missing}"));
        }
        if missing.contains('X') {
            instructions.push_str("\nUse Task Manager to exit.");
        }
        let text: Vec<u16> = instructions.encode_utf16().chain([0]).collect();
        let help = || {
            MessageBoxW(
                null_mut(),
                text.as_ptr(),
                w!("DeskRust  •  Window shortcuts"),
                MB_OKCANCEL,
            )
        };
        if (!quiet || alternate.contains('H') || missing.contains('H') || missing.contains('X'))
            && help() != IDOK
        {
            return;
        }
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            if msg.message != WM_HOTKEY {
                DispatchMessageW(&msg);
                continue;
            }
            let key = msg.wParam as u8;
            if key == b'X' {
                break;
            }
            if key == b'H' {
                help();
                continue;
            }
            if key == b'A' {
                animate = !animate;
                continue;
            }
            let h = GetForegroundWindow();
            if key == b'P' && panel.take().is_some() {
                continue;
            }
            if h.is_null()
                || h == GetShellWindow()
                || h == GetDesktopWindow()
                || GetWindowLongW(h, GWL_STYLE) as u32 & WS_CAPTION != WS_CAPTION
            {
                continue;
            }
            match key {
                b'P' => {
                    panel = thumbnail::Panel::open(h);
                    if panel.is_none() {
                        MessageBoxW(
                            null_mut(),
                            w!("Live thumbnail unavailable."),
                            w!("DeskRust"),
                            MB_ICONWARNING,
                        );
                    }
                }
                b'N' => {
                    ShowWindowAsync(h, SW_MINIMIZE);
                }
                b'U' => {
                    if let Some((window, pid, placement)) = undo {
                        let mut current = 0;
                        GetWindowThreadProcessId(h, &mut current);
                        if window == h && pid == current && SetWindowPlacement(h, &placement) != 0 {
                            undo = None;
                        }
                    }
                }
                b'M' => {
                    ShowWindowAsync(h, SW_MAXIMIZE);
                }
                b'R' => {
                    ShowWindowAsync(h, SW_RESTORE);
                }
                b'T' => {
                    let pinned = GetWindowLongW(h, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST != 0;
                    SetWindowPos(
                        h,
                        if pinned { HWND_NOTOPMOST } else { HWND_TOPMOST },
                        0,
                        0,
                        0,
                        0,
                        SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS,
                    );
                }
                b'0'..=b'9' | b'C' => {
                    if GetWindowLongW(h, GWL_STYLE) as u32 & WS_THICKFRAME == 0 {
                        continue;
                    }
                    let mut info = MONITORINFO {
                        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                        ..Default::default()
                    };
                    if GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut info)
                        == 0
                    {
                        continue;
                    }
                    let r = info.rcWork;
                    let (col, cols, row, rows) = match key {
                        b'0' | b'C' => (0, 1, 0, 1),
                        b'1' | b'2' => (key - b'1', 2, 0, 1),
                        b'3'..=b'5' => (key - b'3', 3, 0, 1),
                        _ => ((key - b'6') % 2, 2, (key - b'6') / 2, 2),
                    };
                    let (x, width) =
                        tile(r.left, r.right - r.left, col.into(), (col + 1).into(), cols);
                    let (y, height) =
                        tile(r.top, r.bottom - r.top, row.into(), (row + 1).into(), rows);
                    let mut old = WINDOWPLACEMENT {
                        length: std::mem::size_of::<WINDOWPLACEMENT>() as u32,
                        ..Default::default()
                    };
                    let mut pid = 0;
                    GetWindowThreadProcessId(h, &mut pid);
                    if GetWindowPlacement(h, &mut old) == 0 {
                        continue;
                    }
                    undo = Some((h, pid, old));
                    let zoomed = IsZoomed(h) != 0;
                    if zoomed {
                        ShowWindowAsync(h, SW_RESTORE);
                    }
                    let mut from = windows_sys::Win32::Foundation::RECT::default();
                    if GetWindowRect(h, &mut from) == 0 {
                        continue;
                    }
                    let start = [
                        from.left,
                        from.top,
                        from.right - from.left,
                        from.bottom - from.top,
                    ];
                    let goal = match key {
                        b'C' => center([x, y, width, height], start[2], start[3]),
                        b'0' => center([x, y, width, height], width * 2 / 3, height * 2 / 3),
                        _ => [x, y, width, height],
                    };
                    let place = |[x, y, w, hgt]: [i32; 4]| {
                        SetWindowPos(
                            h,
                            null_mut(),
                            x,
                            y,
                            w,
                            hgt,
                            SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS,
                        )
                    };
                    let mut enabled = 0i32;
                    if animate
                        && !zoomed
                        && start != goal
                        && SystemParametersInfoW(
                            SPI_GETCLIENTAREAANIMATION,
                            0,
                            (&mut enabled as *mut i32).cast(),
                            0,
                        ) != 0
                        && enabled != 0
                    {
                        let begin = std::time::Instant::now();
                        // Wait for composition only while moving, with a frame cap.
                        for _ in 0..30 {
                            if windows_sys::Win32::Graphics::Dwm::DwmFlush() < 0 {
                                break;
                            }
                            let t = begin.elapsed().as_secs_f64() / 0.14;
                            if t >= 1.0 {
                                break;
                            }
                            if place(frame(start, goal, t)) == 0 {
                                break;
                            }
                        }
                    }
                    place(goal);
                }
                _ => (),
            }
        }
        // Thread hotkeys are released when this thread terminates.
    }
}

fn center([x, y, w, h]: [i32; 4], width: i32, height: i32) -> [i32; 4] {
    let (a, b) = (width.min(w), height.min(h));
    [x + (w - a) / 2, y + (h - b) / 2, a, b]
}

fn frame(from: [i32; 4], to: [i32; 4], t: f64) -> [i32; 4] {
    let progress = 1.0 - (1.0 - t).powi(3);
    std::array::from_fn(|i| (from[i] as f64 + (to[i] - from[i]) as f64 * progress).round() as i32)
}

#[test]
fn center_bounds() {
    assert_eq!(
        center([-1200, 40, 1200, 800], 800, 900),
        [-1000, 40, 800, 800]
    );
}
#[test]
fn motion() {
    let a = [-400, 30, 900, 800];
    let b = [100, 0, 300, 200];
    assert_eq!(frame(a, b, 0.), a);
    assert_eq!(frame(a, b, 1.), b);
    for i in 1..=100 {
        let t = i as f64 / 100.;
        assert!(frame(a, b, t)[0] >= frame(a, b, t - 0.01)[0]);
    }
}
#[cfg(windows)]
mod thumbnail;

fn bind(keys: &[u8], mut register: impl FnMut(u8, bool) -> bool) -> (String, String) {
    let mut alternate = String::new();
    let mut missing = String::new();
    for &key in keys {
        if !register(key, false) {
            if register(key, true) {
                alternate.push(key as char);
            } else {
                missing.push(key as char);
            }
        }
    }
    (alternate, missing)
}

#[test]
fn conflicts_do_not_block_later_keys() {
    let mut calls = vec![];
    let result = bind(b"1HX", |key, shift| {
        calls.push((key, shift));
        key == b'X' || (key == b'H' && shift)
    });
    assert_eq!(result, ("H".into(), "1".into()));
    assert_eq!(
        calls,
        [
            (b'1', false),
            (b'1', true),
            (b'H', false),
            (b'H', true),
            (b'X', false)
        ]
    );
}
