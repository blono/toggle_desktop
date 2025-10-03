#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use anyhow::{bail, Result};

#[cfg(target_os = "windows")]
use windows::{core::w, Win32::{Foundation::{HWND, LPARAM, LRESULT, WPARAM}, Graphics::Gdi::UpdateWindow, UI::WindowsAndMessaging::{CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, PostQuitMessage, RegisterClassW, ShowWindow, TranslateMessage, MSG, SW_SHOWNORMAL, WINDOW_EX_STYLE, WM_CLOSE, WM_DESTROY, WNDCLASSW, WS_OVERLAPPEDWINDOW}}};

pub fn create_window() -> Result<HWND> {
    let class_name = w!("toggle_desktop");
    let winc = WNDCLASSW {
        lpfnWndProc: Some(wnd_proc),
        lpszClassName: class_name,
        ..Default::default()
    };

    if unsafe { RegisterClassW(&winc) } == 0 {
        bail!("RegisterClassW failed");
    }

    unsafe {
        Ok(CreateWindowExW(WINDOW_EX_STYLE(0), class_name, w!("ToggleDesktop"), WS_OVERLAPPEDWINDOW, 0, 0, 500, 500, None, None, None, None)?)
    }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
    match msg {
        WM_CLOSE => {
            let _ = unsafe { DestroyWindow(hwnd) };
        },
        WM_DESTROY => {
            unsafe { PostQuitMessage(0); }
        }
        _ => {
            return unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) };
        }
    }

    LRESULT(0)
}

fn main() -> Result<()> {
    unsafe {
        let hwnd = create_window()?;

        let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
        let _ = UpdateWindow(hwnd);

        let mut msg = MSG::default();

        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    Ok(())
}
