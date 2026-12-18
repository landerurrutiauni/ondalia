//! Ventana nativa donde VLC dibuja el vídeo, por debajo de la interfaz web.
//!
//! La interfaz es una página con el fondo transparente. Dentro del contenedor
//! del WebView (`WRY_WEBVIEW`) se crea una ventana hija negra, al fondo del
//! orden de apilamiento, y la página deja un hueco transparente donde va el
//! vídeo. Lo que la página pinta encima (controles, degradados, menús) se ve
//! sobre la imagen.
//!
//! La ventana hija no lleva `WS_CLIPSIBLINGS`: si la llevara, el propio
//! WebView (que está encima y ocupa todo) la recortaría entera.

use std::ffi::c_void;

/// Rectángulo en píxeles físicos, relativo a la esquina de la página.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

pub struct VideoHost {
    // El HWND se guarda como entero para que el estado sea `Send + Sync`.
    hwnd: isize,
}

#[cfg(windows)]
mod imp {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::Graphics::Gdi::{BLACK_BRUSH, GetStockObject, HBRUSH};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, FindWindowExW, HWND_BOTTOM, RegisterClassW, SW_HIDE,
        SWP_NOACTIVATE, SWP_SHOWWINDOW, SetWindowPos, ShowWindow, WNDCLASSW, WS_CHILD,
        WS_CLIPCHILDREN,
    };

    use super::{Rect, VideoHost};

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    pub fn create(window: &tauri::WebviewWindow) -> Option<VideoHost> {
        let RawWindowHandle::Win32(handle) = window.window_handle().ok()?.as_raw() else {
            return None;
        };
        let top = handle.hwnd.get() as HWND;
        unsafe {
            let host = FindWindowExW(
                top,
                std::ptr::null_mut(),
                wide("WRY_WEBVIEW").as_ptr(),
                std::ptr::null(),
            );
            let parent = if host.is_null() { top } else { host };
            let class = wide("OndaliaVideo");
            let instance = GetModuleHandleW(std::ptr::null());
            let wc = WNDCLASSW {
                lpfnWndProc: Some(DefWindowProcW),
                hInstance: instance,
                hbrBackground: GetStockObject(BLACK_BRUSH) as HBRUSH,
                lpszClassName: class.as_ptr(),
                ..std::mem::zeroed()
            };
            RegisterClassW(&wc);
            let hwnd = CreateWindowExW(
                0,
                class.as_ptr(),
                wide("Ondalia video").as_ptr(),
                WS_CHILD | WS_CLIPCHILDREN,
                0,
                0,
                16,
                16,
                parent,
                std::ptr::null_mut(),
                instance,
                std::ptr::null(),
            );
            if hwnd.is_null() {
                return None;
            }
            Some(VideoHost {
                hwnd: hwnd as isize,
            })
        }
    }

    pub fn place(host: &VideoHost, rect: Option<Rect>) {
        let hwnd = host.hwnd as HWND;
        unsafe {
            match rect {
                Some(r) if r.w > 0 && r.h > 0 => {
                    SetWindowPos(
                        hwnd,
                        HWND_BOTTOM,
                        r.x,
                        r.y,
                        r.w,
                        r.h,
                        SWP_NOACTIVATE | SWP_SHOWWINDOW,
                    );
                }
                _ => {
                    ShowWindow(hwnd, SW_HIDE);
                }
            }
        }
    }
}

impl VideoHost {
    #[cfg(windows)]
    pub fn create(window: &tauri::WebviewWindow) -> Option<Self> {
        imp::create(window)
    }

    #[cfg(not(windows))]
    pub fn create(_window: &tauri::WebviewWindow) -> Option<Self> {
        None
    }

    /// Ventana en la que VLC tiene que dibujar.
    pub fn handle(&self) -> *mut c_void {
        self.hwnd as *mut c_void
    }

    /// Coloca el vídeo en `rect` o lo oculta con `None`. Debe llamarse desde
    /// el hilo principal, que es el dueño de la ventana.
    pub fn place(&self, rect: Option<Rect>) {
        #[cfg(windows)]
        imp::place(self, rect);
        #[cfg(not(windows))]
        let _ = rect;
    }
}
