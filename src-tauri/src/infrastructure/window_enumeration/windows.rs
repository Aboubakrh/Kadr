//! Win32 : `EnumWindows` sur les fenêtres visibles et non réduites.

use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM, RECT, TRUE};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowRect, GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId, IsIconic,
    IsWindowVisible,
};

use super::NativeWindow;
use crate::application::error::AppResult;
use crate::domain::capture::WindowInfo;
use crate::domain::geometry::Rect;

unsafe fn describe(hwnd: HWND) -> Option<NativeWindow> {
    if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 {
        return None;
    }
    let length = usize::try_from(GetWindowTextLengthW(hwnd)).ok().filter(|l| *l > 0)?;
    let mut buffer = vec![0u16; length + 1];
    let copied = GetWindowTextW(hwnd, buffer.as_mut_ptr(), i32::try_from(buffer.len()).ok()?);
    let title = String::from_utf16_lossy(&buffer[..usize::try_from(copied).ok()?]);
    let mut rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    if GetWindowRect(hwnd, &mut rect) == 0 {
        return None;
    }
    let mut pid = 0u32;
    GetWindowThreadProcessId(hwnd, &mut pid);
    Some(NativeWindow {
        info: WindowInfo {
            id: (hwnd as isize).to_string(),
            title,
            bounds: Rect {
                x: rect.left,
                y: rect.top,
                width: u32::try_from(rect.right - rect.left).unwrap_or(0),
                height: u32::try_from(rect.bottom - rect.top).unwrap_or(0),
            },
        },
        pid: Some(pid),
    })
}

unsafe extern "system" fn collect(hwnd: HWND, state: LPARAM) -> BOOL {
    let windows = &mut *(state as *mut Vec<NativeWindow>);
    if let Some(window) = describe(hwnd) {
        windows.push(window);
    }
    TRUE
}

pub fn list_windows() -> AppResult<Vec<NativeWindow>> {
    let mut windows: Vec<NativeWindow> = Vec::new();
    // SAFETY : le pointeur reste valide pendant tout l'appel synchrone à EnumWindows.
    unsafe {
        EnumWindows(Some(collect), std::ptr::addr_of_mut!(windows) as LPARAM);
    }
    Ok(windows)
}
