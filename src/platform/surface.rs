//! The renderer writes BGRA directly into one top-down Windows DIB.
use anyhow::{Context, Result, ensure};
use std::{
    mem::size_of,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::{HWND, POINT, SIZE},
    Graphics::Gdi::*,
    UI::WindowsAndMessaging::*,
};
use winit::{
    raw_window_handle::{HasWindowHandle, RawWindowHandle},
    window::Window,
};

pub struct Surface {
    dc: HDC,
    bitmap: HBITMAP,
    original: HGDIOBJ,
    bits: *mut [u8; 4],
    pub size: [usize; 2],
}
impl Surface {
    pub fn new([w, h]: [usize; 2]) -> Result<Self> {
        ensure!(
            w > 0 && h > 0 && w <= 32768 && h <= 32768,
            "Tamanho de janela inválido"
        );
        // SAFETY: BITMAPINFO contains only integer fields and a fixed color table.
        let mut info: BITMAPINFO = unsafe { std::mem::zeroed() };
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = w as i32;
        info.bmiHeader.biHeight = -(h as i32);
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        let mut bits = null_mut();
        // SAFETY: null selects the current display. The descriptor is initialized
        // for uncompressed 32-bit rows, with no palette or shared mapping.
        unsafe {
            let dc = CreateCompatibleDC(null_mut());
            ensure!(!dc.is_null(), "Falha ao criar a superfície de exibição");
            let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if bitmap.is_null() {
                DeleteDC(dc);
                anyhow::bail!("Memória insuficiente para exibir a janela");
            }
            let original = SelectObject(dc, bitmap);
            if original.is_null() {
                DeleteObject(bitmap);
                DeleteDC(dc);
                anyhow::bail!("Falha ao selecionar a superfície de exibição");
            }
            Ok(Self {
                dc,
                bitmap,
                original,
                bits: bits.cast(),
                size: [w, h],
            })
        }
    }
    pub fn pixels(&mut self) -> &mut [[u8; 4]] {
        // SAFETY: each row is width*4 bytes (already DWORD aligned). The
        // exclusive borrow cannot outlive the DIB or overlap a presentation.
        unsafe { std::slice::from_raw_parts_mut(self.bits, self.size[0] * self.size[1]) }
    }
    pub fn show(&self, window: &Window) -> Result<()> {
        let RawWindowHandle::Win32(handle) = window.window_handle()?.as_raw() else {
            anyhow::bail!("Janela Win32 necessária")
        };
        let hwnd = handle.hwnd.get() as HWND;
        let size = SIZE {
            cx: self.size[0] as i32,
            cy: self.size[1] as i32,
        };
        let source = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        // SAFETY: all Win32 resources are live and used on their owning UI
        // thread. winit may reset the extended style when switching modes.
        unsafe {
            let style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
            if style & WS_EX_LAYERED == 0 {
                SetWindowLongW(hwnd, GWL_EXSTYLE, (style | WS_EX_LAYERED) as i32);
            }
            if UpdateLayeredWindow(
                hwnd,
                null_mut(),
                null(),
                &size,
                self.dc,
                &source,
                0,
                &blend,
                ULW_ALPHA,
            ) == 0
            {
                return Err(std::io::Error::last_os_error()).context("Falha ao exibir Sara");
            }
        }
        Ok(())
    }
}
impl Drop for Surface {
    fn drop(&mut self) {
        // SAFETY: deselect the owned bitmap before freeing it and the memory DC.
        unsafe {
            SelectObject(self.dc, self.original);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}
