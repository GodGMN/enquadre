use image::RgbaImage;
use std::{mem::size_of, ptr::{null, null_mut}};
use windows_sys::Win32::{
    Foundation::{HWND, RECT},
    Graphics::Gdi::*,
    System::{DataExchange::*, LibraryLoader::GetModuleHandleW, Memory::*},
    UI::WindowsAndMessaging::*,
};

const CF_DIB: u32 = 8;

fn info(width: u32, height: u32) -> BITMAPINFO {
    BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width as i32,
            biHeight: -(height as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..Default::default()
        },
        ..Default::default()
    }
}

/// Owns the DIB section after capture. GDI has finished writing before the pixels are exposed.
pub struct Screenshot {
    bitmap: HBITMAP,
    bytes: std::ptr::NonNull<u8>,
    len: usize,
}

impl std::ops::Deref for Screenshot {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        // The bitmap owns this mapping and is never selected into another DC.
        unsafe { std::slice::from_raw_parts(self.bytes.as_ptr(), self.len) }
    }
}

impl Drop for Screenshot {
    fn drop(&mut self) {
        unsafe { DeleteObject(self.bitmap) };
    }
}

/// Captures the whole virtual desktop as BGRA, with the mouse pointer drawn in when `cursor`.
pub fn capture(cursor: bool) -> Option<(RECT, Screenshot)> {
    unsafe {
        let x = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let y = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let width = GetSystemMetrics(SM_CXVIRTUALSCREEN);
        let height = GetSystemMetrics(SM_CYVIRTUALSCREEN);
        if width <= 0 || height <= 0 {
            return None;
        }
        let desktop = GetDC(null_mut());
        if desktop.is_null() {
            return None;
        }
        let memory = CreateCompatibleDC(desktop);
        let mut bits = null_mut();
        let bitmap = CreateDIBSection(
            desktop,
            &info(width as u32, height as u32),
            DIB_RGB_COLORS,
            &mut bits,
            null_mut(),
            0,
        );
        let mut captured = None;
        if !memory.is_null() && !bitmap.is_null() {
            let old = SelectObject(memory, bitmap);
            if !old.is_null() {
                if BitBlt(
                    memory,
                    0,
                    0,
                    width,
                    height,
                    desktop,
                    x,
                    y,
                    SRCCOPY | CAPTUREBLT,
                ) != 0
                {
                    if cursor {
                        draw_cursor(memory, x, y);
                    }
                    GdiFlush();
                    let pixels = Screenshot {
                        bitmap,
                        bytes: std::ptr::NonNull::new(bits.cast()).expect("a DIB section has pixels"),
                        len: width as usize * height as usize * 4,
                    };
                    let bounds = RECT {
                        left: x,
                        top: y,
                        right: x + width,
                        bottom: y + height,
                    };
                    captured = Some((bounds, pixels));
                }
                SelectObject(memory, old);
            }
        }
        if captured.is_none() && !bitmap.is_null() {
            DeleteObject(bitmap);
        }
        if !memory.is_null() {
            DeleteDC(memory);
        }
        ReleaseDC(null_mut(), desktop);
        captured
    }
}

/// Draws an overlay-relative rectangle from the top-down screenshot, including across display devices.
pub fn draw_region(dc: HDC, area: RECT, stride_pixels: u32, pixels: &Screenshot) {
    let stride = stride_pixels as usize * 4;
    let rows = &pixels[area.top as usize * stride..area.bottom as usize * stride];
    let width = (area.right - area.left) as u32;
    let height = (area.bottom - area.top) as u32;
    unsafe {
        SetDIBitsToDevice(
            dc,
            area.left,
            area.top,
            width,
            height,
            area.left,
            0,
            0,
            height,
            rows.as_ptr().cast(),
            &info(stride_pixels, height),
            DIB_RGB_COLORS,
        );
    }
}

pub fn draw(dc: HDC, bounds: RECT, width: u32, height: u32, pixels: &[u8]) {
    unsafe {
        StretchDIBits(
            dc,
            bounds.left,
            bounds.top,
            bounds.right - bounds.left,
            bounds.bottom - bounds.top,
            0,
            0,
            width as i32,
            height as i32,
            pixels.as_ptr().cast(),
            &info(width, height),
            DIB_RGB_COLORS,
            SRCCOPY,
        );
    }
}

pub fn copy(owner: HWND, image: &RgbaImage) -> bool {
    unsafe {
        let mut header = info(image.width(), image.height()).bmiHeader;
        header.biHeight = image.height() as i32;
        let header_size = size_of::<BITMAPINFOHEADER>();
        let memory = GlobalAlloc(
            GMEM_MOVEABLE | GMEM_ZEROINIT,
            header_size + image.as_raw().len(),
        );
        if memory.is_null() {
            return false;
        }
        let dest = GlobalLock(memory).cast::<u8>();
        if dest.is_null() {
            windows_sys::Win32::Foundation::GlobalFree(memory);
            return false;
        }
        dest.cast::<BITMAPINFOHEADER>().write(header);
        let stride = image.width() as usize * 4;
        let destination =
            std::slice::from_raw_parts_mut(dest.add(header_size), image.as_raw().len());
        for (input, output) in image
            .as_raw()
            .chunks_exact(stride)
            .rev()
            .zip(destination.chunks_exact_mut(stride))
        {
            for (rgba, bgra) in input.chunks_exact(4).zip(output.chunks_exact_mut(4)) {
                bgra.copy_from_slice(&[rgba[2], rgba[1], rgba[0], rgba[3]]);
            }
        }
        GlobalUnlock(memory);
        let copied = if OpenClipboard(owner) != 0 {
            // CF_DIB transfers ownership to Windows immediately.
            let success = EmptyClipboard() != 0 && !SetClipboardData(CF_DIB, memory).is_null();
            if success {
                set_png(image);
            }
            CloseClipboard();
            success
        } else {
            false
        };
        if !copied {
            windows_sys::Win32::Foundation::GlobalFree(memory);
        }
        copied
    }
}

/// The clipboard's bitmap, if it holds one. Windows synthesizes CF_DIB from other bitmap formats,
/// so this covers screenshots copied from most apps.
pub fn paste(owner: HWND) -> Option<RgbaImage> {
    unsafe {
        if OpenClipboard(owner) == 0 {
            return None;
        }
        let handle = GetClipboardData(CF_DIB);
        let bytes = if handle.is_null() {
            None
        } else {
            let data = GlobalLock(handle).cast::<u8>();
            let bytes = (!data.is_null())
                .then(|| std::slice::from_raw_parts(data, GlobalSize(handle)).to_vec());
            GlobalUnlock(handle);
            bytes
        };
        CloseClipboard();
        let dib = bytes?;
        // Prefix a BMP file header so the image crate can decode the DIB.
        let field = |at: usize, len: usize| {
            dib.get(at..at + len)
                .map(|b| b.iter().rev().fold(0u32, |v, &x| v << 8 | u32::from(x)))
        };
        let header = field(0, 4)?;
        let bits = field(14, 2)?;
        let compression = field(16, 4)?;
        let used = field(32, 4)?;
        let masks = if header == 40 && compression == 3 { 12 } else { 0 };
        let palette = match (used, bits) {
            (0, 1..=8) => 4 << bits,
            (n, _) => n * 4,
        };
        let offset = 14 + header + masks + palette;
        let mut file = Vec::with_capacity(14 + dib.len());
        file.extend_from_slice(b"BM");
        file.extend_from_slice(&(14 + dib.len() as u32).to_le_bytes());
        file.extend_from_slice(&[0; 4]);
        file.extend_from_slice(&offset.to_le_bytes());
        file.extend_from_slice(&dib);
        let mut image = image::load_from_memory_with_format(&file, image::ImageFormat::Bmp)
            .ok()?
            .to_rgba8();
        // 32-bit clipboard bitmaps usually leave alpha at zero; treat them as opaque.
        if image.pixels().all(|p| p.0[3] == 0) {
            image.pixels_mut().for_each(|p| p.0[3] = 255);
        }
        Some(image)
    }
}

/// Adds the registered "PNG" clipboard format next to CF_DIB. Apps that read it (browsers,
/// chat apps, Office) keep transparency, such as a frame's rounded corners; the rest use the
/// bitmap. Must run while the clipboard is open.
unsafe fn set_png(image: &RgbaImage) {
    let mut bytes = Vec::new();
    if image::DynamicImage::ImageRgba8(image.clone())
        .write_to(&mut std::io::Cursor::new(&mut bytes), image::ImageFormat::Png)
        .is_err()
    {
        return;
    }
    unsafe {
        let format = RegisterClipboardFormatW(windows_sys::w!("PNG"));
        let memory = GlobalAlloc(GMEM_MOVEABLE, bytes.len());
        if format == 0 || memory.is_null() {
            return;
        }
        let dest = GlobalLock(memory).cast::<u8>();
        if dest.is_null() {
            windows_sys::Win32::Foundation::GlobalFree(memory);
            return;
        }
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), dest, bytes.len());
        GlobalUnlock(memory);
        if SetClipboardData(format, memory).is_null() {
            windows_sys::Win32::Foundation::GlobalFree(memory);
        }
    }
}

/// Draws a premultiplied RGBA sprite at (x, y) with per-pixel alpha.
pub fn blend(dc: HDC, x: i32, y: i32, sprite: &crate::chrome::Sprite) {
    let (x, y) = (x - sprite.inset, y - sprite.inset);
    unsafe {
        let mut bits = null_mut();
        let header = info(sprite.width, sprite.height);
        let bitmap = CreateDIBSection(dc, &header, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if bitmap.is_null() {
            return;
        }
        // AlphaBlend wants premultiplied BGRA; the sprite is premultiplied RGBA.
        let out = std::slice::from_raw_parts_mut(bits.cast::<u8>(), sprite.rgba.len());
        for (dst, src) in out.chunks_exact_mut(4).zip(sprite.rgba.chunks_exact(4)) {
            dst.copy_from_slice(&[src[2], src[1], src[0], src[3]]);
        }
        let source = CreateCompatibleDC(dc);
        let previous = SelectObject(source, bitmap);
        let (w, h) = (sprite.width as i32, sprite.height as i32);
        let function = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        GdiAlphaBlend(dc, x, y, w, h, source, 0, 0, w, h, function);
        SelectObject(source, previous);
        DeleteDC(source);
        DeleteObject(bitmap);
    }
}

/// Draws the current mouse pointer into `dc`, whose origin is the screen point (`x`, `y`).
fn draw_cursor(dc: HDC, x: i32, y: i32) {
    unsafe {
        let mut info = CURSORINFO {
            cbSize: size_of::<CURSORINFO>() as u32,
            ..Default::default()
        };
        if GetCursorInfo(&mut info) == 0 || info.flags & CURSOR_SHOWING == 0 || info.hCursor.is_null() {
            return;
        }
        let mut icon = ICONINFO::default();
        if GetIconInfo(info.hCursor, &mut icon) == 0 {
            return;
        }
        DrawIconEx(
            dc,
            info.ptScreenPos.x - x - icon.xHotspot as i32,
            info.ptScreenPos.y - y - icon.yHotspot as i32,
            info.hCursor,
            0,
            0,
            0,
            null_mut(),
            DI_NORMAL,
        );
        // GetIconInfo hands over copies of the cursor's bitmaps.
        if !icon.hbmMask.is_null() {
            DeleteObject(icon.hbmMask);
        }
        if !icon.hbmColor.is_null() {
            DeleteObject(icon.hbmColor);
        }
    }
}

/// Puts `text` on the clipboard as Unicode text.
pub fn copy_text(owner: HWND, text: &str) -> bool {
    if owner.is_null() {
        // EmptyClipboard would throw away the previous contents without assigning an owner.
        return false;
    }
    let wide: Vec<u16> = text.encode_utf16().chain([0]).collect();
    unsafe {
        let memory = GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2);
        if memory.is_null() {
            return false;
        }
        let dest = GlobalLock(memory).cast::<u16>();
        if dest.is_null() {
            windows_sys::Win32::Foundation::GlobalFree(memory);
            return false;
        }
        std::ptr::copy_nonoverlapping(wide.as_ptr(), dest, wide.len());
        GlobalUnlock(memory);
        // CF_UNICODETEXT = 13.
        let copied = OpenClipboard(owner) != 0 && {
            let ok = EmptyClipboard() != 0 && !SetClipboardData(13, memory).is_null();
            CloseClipboard();
            ok
        };
        if !copied {
            windows_sys::Win32::Foundation::GlobalFree(memory);
        }
        copied
    }
}

/// The after-capture worker can finish after its originating window has closed.
pub fn copy_text_from_worker(text: &str) -> bool {
    unsafe {
        let owner = CreateWindowExW(
            0, windows_sys::w!("STATIC"), null(), 0, 0, 0, 0, 0,
            HWND_MESSAGE, null_mut(), GetModuleHandleW(null()), null(),
        );
        if owner.is_null() {
            return false;
        }
        let copied = copy_text(owner, text);
        DestroyWindow(owner);
        copied
    }
}

/// Shows `sprite` as the whole content of the layered window `hwnd`, its content's top-left at
/// `(x, y)` on screen. Layered windows are composited by Windows with per-pixel alpha, so the
/// sprite's rounded corners and shadow blend with whatever is beneath.
pub fn show_layered(hwnd: HWND, x: i32, y: i32, sprite: &crate::chrome::Sprite) {
    use windows_sys::Win32::{
        Foundation::{POINT, SIZE},
        UI::WindowsAndMessaging::{ULW_ALPHA, UpdateLayeredWindow},
    };
    unsafe {
        let screen = GetDC(null_mut());
        let mut bits = null_mut();
        let header = info(sprite.width, sprite.height);
        let bitmap = CreateDIBSection(screen, &header, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if !bitmap.is_null() {
            // UpdateLayeredWindow wants premultiplied BGRA; the sprite is premultiplied RGBA.
            let out = std::slice::from_raw_parts_mut(bits.cast::<u8>(), sprite.rgba.len());
            for (dst, src) in out.chunks_exact_mut(4).zip(sprite.rgba.chunks_exact(4)) {
                dst.copy_from_slice(&[src[2], src[1], src[0], src[3]]);
            }
            let source = CreateCompatibleDC(screen);
            let previous = SelectObject(source, bitmap);
            let at = POINT { x: x - sprite.inset, y: y - sprite.inset };
            let size = SIZE { cx: sprite.width as i32, cy: sprite.height as i32 };
            let origin = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            UpdateLayeredWindow(hwnd, screen, &at, &size, source, &origin, 0, &blend, ULW_ALPHA);
            SelectObject(source, previous);
            DeleteDC(source);
            DeleteObject(bitmap);
        }
        ReleaseDC(null_mut(), screen);
    }
}
