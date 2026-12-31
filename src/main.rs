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
    let keys = b"123456789MRTX";
    // All handles are borrowed from User32 on the message thread. Output
    // structs are initialized before passing writable pointers to Win32.
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        for &key in keys {
            if RegisterHotKey(
                null_mut(),
                key.into(),
                MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_NOREPEAT,
                key.into(),
            ) == 0
            {
                MessageBoxW(
                    null_mut(),
                    w!(
                        "A shortcut is busy. Check if DeskRust is already running. DeskRust will exit."
                    ),
                    w!("DeskRust"),
                    MB_ICONWARNING,
                );
                return;
            }
        }
        if MessageBoxW(
            null_mut(),
            w!(
                "Hold Ctrl + Alt + Shift and press\n\n1 / 2     Left / right half\n3 / 4 / 5     Left / middle / right third\n6 / 7     Upper left / right quarter\n8 / 9     Lower left / right quarter\nM     Maximize\nR     Restore\nT     Toggle always on top\nX     Exit DeskRust\n\nOK starts background controls. Cancel exits."
            ),
            w!("DeskRust  •  Window shortcuts"),
            MB_OKCANCEL,
        ) != IDOK
        {
            return;
        }
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            if msg.message != WM_HOTKEY {
                continue;
            }
            let key = msg.wParam as u8;
            if key == b'X' {
                break;
            }
            let h = GetForegroundWindow();
            if h.is_null()
                || h == GetShellWindow()
                || h == GetDesktopWindow()
                || GetWindowLongW(h, GWL_STYLE) as u32 & WS_CAPTION != WS_CAPTION
            {
                continue;
            }
            match key {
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
                b'1'..=b'9' => {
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
                        b'1' | b'2' => (key - b'1', 2, 0, 1),
                        b'3'..=b'5' => (key - b'3', 3, 0, 1),
                        _ => ((key - b'6') % 2, 2, (key - b'6') / 2, 2),
                    };
                    let (x, width) =
                        tile(r.left, r.right - r.left, col.into(), (col + 1).into(), cols);
                    let (y, height) =
                        tile(r.top, r.bottom - r.top, row.into(), (row + 1).into(), rows);
                    if IsZoomed(h) != 0 {
                        ShowWindowAsync(h, SW_RESTORE);
                    }
                    SetWindowPos(
                        h,
                        null_mut(),
                        x,
                        y,
                        width,
                        height,
                        SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS,
                    );
                }
                _ => (),
            }
        }
        // Thread hotkeys are released when this thread terminates.
    }
}
