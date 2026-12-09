#[cfg(windows)]
fn icon_data_uri(ext: &str, is_dir: bool, size: u32) -> Option<String> {
    use std::ffi::c_void;
    use std::mem::size_of;

    use base64::engine::general_purpose::STANDARD;
    use base64::Engine;
    use image::codecs::png::PngEncoder;
    use image::{ExtendedColorType, ImageEncoder};
    use windows::core::PCWSTR;
    use windows::Win32::Graphics::Gdi::{
        DeleteObject, GetDC, GetDIBits, GetObjectW, ReleaseDC, BITMAP, BITMAPINFO,
        BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
    };
    use windows::Win32::Storage::FileSystem::{
        FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_NORMAL,
    };
    use windows::Win32::UI::Shell::{
        SHGetFileInfoW, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON, SHGFI_SMALLICON,
        SHGFI_USEFILEATTRIBUTES,
    };
    use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO};

    unsafe fn encode(icon: HICON) -> Option<Vec<u8>> {
        let mut info: ICONINFO = std::mem::zeroed();
        GetIconInfo(icon, &mut info).ok()?;
        let color = info.hbmColor;
        let mask = info.hbmMask;

        let result = (|| -> Option<Vec<u8>> {
            if color.is_invalid() {
                return None;
            }
            let mut bitmap: BITMAP = std::mem::zeroed();
            let read = GetObjectW(
                color.into(),
                size_of::<BITMAP>() as i32,
                Some(&mut bitmap as *mut _ as *mut c_void),
            );
            if read == 0 || bitmap.bmWidth <= 0 || bitmap.bmHeight <= 0 {
                return None;
            }
            let width = bitmap.bmWidth as u32;
            let height = bitmap.bmHeight as u32;

            let mut bmi: BITMAPINFO = std::mem::zeroed();
            bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            bmi.bmiHeader.biWidth = width as i32;
            bmi.bmiHeader.biHeight = -(height as i32);
            bmi.bmiHeader.biPlanes = 1;
            bmi.bmiHeader.biBitCount = 32;
            bmi.bmiHeader.biCompression = BI_RGB.0;

            let mut buffer = vec![0u8; (width * height * 4) as usize];
            let dc = GetDC(None);
            let lines = GetDIBits(
                dc,
                color,
                0,
                height,
                Some(buffer.as_mut_ptr() as *mut c_void),
                &mut bmi,
                DIB_RGB_COLORS,
            );
            ReleaseDC(None, dc);
            if lines == 0 {
                return None;
            }

            let has_alpha = buffer.chunks_exact(4).any(|px| px[3] != 0);
            let mut rgba = vec![0u8; buffer.len()];
            for (index, px) in buffer.chunks_exact(4).enumerate() {
                let offset = index * 4;
                rgba[offset] = px[2];
                rgba[offset + 1] = px[1];
                rgba[offset + 2] = px[0];
                rgba[offset + 3] = if has_alpha { px[3] } else { 255 };
            }

            let mut png = Vec::new();
            PngEncoder::new(&mut png)
                .write_image(&rgba, width, height, ExtendedColorType::Rgba8)
                .ok()?;
            Some(png)
        })();

        if !color.is_invalid() {
            let _ = DeleteObject(color.into());
        }
        if !mask.is_invalid() {
            let _ = DeleteObject(mask.into());
        }
        result
    }

    let fake = if is_dir {
        "folder".to_string()
    } else if ext.is_empty() {
        "file".to_string()
    } else {
        format!("file.{ext}")
    };
    let mut wide: Vec<u16> = fake.encode_utf16().collect();
    wide.push(0);

    let attributes = if is_dir {
        FILE_ATTRIBUTE_DIRECTORY
    } else {
        FILE_ATTRIBUTE_NORMAL
    };
    let flags = if size >= 32 {
        SHGFI_ICON | SHGFI_USEFILEATTRIBUTES | SHGFI_LARGEICON
    } else {
        SHGFI_ICON | SHGFI_USEFILEATTRIBUTES | SHGFI_SMALLICON
    };

    let mut shfi: SHFILEINFOW = unsafe { std::mem::zeroed() };
    let ok = unsafe {
        SHGetFileInfoW(
            PCWSTR(wide.as_ptr()),
            attributes,
            Some(&mut shfi as *mut SHFILEINFOW),
            size_of::<SHFILEINFOW>() as u32,
            flags,
        )
    };
    if ok == 0 || shfi.hIcon.is_invalid() {
        return None;
    }

    let png = unsafe { encode(shfi.hIcon) };
    unsafe {
        let _ = DestroyIcon(shfi.hIcon);
    }
    png.map(|bytes| format!("data:image/png;base64,{}", STANDARD.encode(bytes)))
}

#[cfg(not(windows))]
fn icon_data_uri(_ext: &str, _is_dir: bool, _size: u32) -> Option<String> {
    None
}

#[tauri::command]
pub fn get_icon(
    state: tauri::State<'_, crate::AppState>,
    ext: String,
    is_dir: bool,
    size: u32,
) -> Option<String> {
    let size = size.clamp(16, 256);
    let ext = ext.to_lowercase();
    let key = format!("{}|{}|{}", if is_dir { "d" } else { "f" }, ext, size);

    if let Ok(cache) = state.icons.lock() {
        if let Some(value) = cache.get(&key) {
            return value.clone();
        }
    }

    let value = icon_data_uri(&ext, is_dir, size);
    if let Ok(mut cache) = state.icons.lock() {
        cache.insert(key, value.clone());
    }
    value
}
