use std::ptr::null_mut;
use windows_sys::{
    Win32::{
        Foundation::*,
        Graphics::{Dwm::*, Gdi::*},
        UI::WindowsAndMessaging::*,
    },
    core::w,
};

pub struct Panel {
    window: HWND,
    id: isize,
}
impl Panel {
    // Create a nonactivating top-level destination owned by the message thread.
    pub fn open(source: HWND) -> Option<Self> {
        unsafe {
            let mut info = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            if GetMonitorInfoW(
                MonitorFromWindow(source, MONITOR_DEFAULTTONEAREST),
                &mut info,
            ) == 0
            {
                return None;
            }
            let r = info.rcWork;
            let mut size = RECT::default();
            if GetWindowRect(source, &mut size) == 0 {
                return None;
            }
            let (w, h) = (size.right - size.left, size.bottom - size.top);
            if w <= 0 || h <= 0 {
                return None;
            }
            let scale = (360. / w as f64).min(240. / h as f64).min(1.);
            let (width, height) = (
                ((w as f64 * scale) as i32).max(1),
                ((h as f64 * scale) as i32).max(1),
            );
            let window = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST,
                w!("STATIC"),
                w!("DeskRust"),
                WS_POPUP,
                r.right - width - 16,
                r.bottom - height - 16,
                width,
                height,
                null_mut(),
                null_mut(),
                null_mut(),
                std::ptr::null(),
            );
            if window.is_null() {
                return None;
            }
            let mut panel = Self { window, id: 0 };
            if DwmRegisterThumbnail(window, source, &mut panel.id) < 0 {
                return None;
            }
            let props = DWM_THUMBNAIL_PROPERTIES {
                dwFlags: DWM_TNP_VISIBLE | DWM_TNP_RECTDESTINATION,
                fVisible: 1,
                rcDestination: RECT {
                    left: 0,
                    top: 0,
                    right: width,
                    bottom: height,
                },
                ..Default::default()
            };
            if DwmUpdateThumbnailProperties(panel.id, &props) < 0 {
                return None;
            }
            ShowWindow(window, SW_SHOWNOACTIVATE);
            Some(panel)
        }
    }
}
impl Drop for Panel {
    fn drop(&mut self) {
        // Both resources belong to this instance and are released on its creator thread.
        unsafe {
            if self.id != 0 {
                DwmUnregisterThumbnail(self.id);
            }
            DestroyWindow(self.window);
        }
    }
}
