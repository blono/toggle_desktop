#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use anyhow::{Context as _, Result};

use scopeguard::defer;

#[cfg(target_os = "windows")]
use windows::{core::GUID, Win32::{System::Com::{CoCreateInstance, CoInitialize, CoUninitialize, CLSCTX_SERVER}, UI::Shell::IShellDispatch4}};

// https://learn.microsoft.com/en-us/answers/questions/1075226/how-to-use-folder-api-with-rust
const CLSID_SHELL: GUID = GUID {
    data1: 0x13709620,
    data2: 0xC279,
    data3: 0x11CE,
    data4: [0xA4, 0x9E, 0x44, 0x45, 0x53, 0x54, 0x00, 0x00],
};

fn main() -> Result<()> {
    unsafe {
        let _ = CoInitialize(None);
        defer! { 
            CoUninitialize();
        }

        let shell: IShellDispatch4 = CoCreateInstance(&CLSID_SHELL, None, CLSCTX_SERVER).with_context(|| format!("CoCreateInstance failed"))?;
        shell.ToggleDesktop().with_context(|| format!("ToggleDesktop failed"))?;
    }

    Ok(())
}
