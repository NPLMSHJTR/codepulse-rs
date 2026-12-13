//! WebAssembly C-ABI Exports for `codepulse-rs` (Multi-File Folder & Snippet Live Auditor).

use std::ptr;

use crate::analyzer::{aggregate_report, analyze_source, FileMetrics};
use crate::report::{format_json, format_markdown, render_svg_badge};

pub struct WasmPulse {
    files: Vec<FileMetrics>,
    path_buf: Vec<u8>,
    src_buf: Vec<u8>,
    out_buf: Vec<u8>,
}

#[no_mangle]
pub extern "C" fn cp_create() -> *mut WasmPulse {
    Box::into_raw(Box::new(WasmPulse {
        files: Vec::new(),
        path_buf: Vec::with_capacity(256),
        src_buf: Vec::with_capacity(32_768),
        out_buf: Vec::with_capacity(16_384),
    }))
}

/// Clear all accumulated analyzed files for a fresh session/folder drop.
///
/// # Safety
/// `ptr` must be null or a valid pointer returned by `cp_create`.
#[no_mangle]
pub unsafe extern "C" fn cp_reset(ptr: *mut WasmPulse) {
    if let Some(cp) = ptr.as_mut() {
        cp.files.clear();
    }
}

/// Allocate writable buffer for file path UTF-8 bytes.
///
/// # Safety
/// `ptr` must be null or a valid pointer returned by `cp_create`.
#[no_mangle]
pub unsafe extern "C" fn cp_alloc_path(ptr: *mut WasmPulse, len: usize) -> *mut u8 {
    let Some(cp) = ptr.as_mut() else {
        return ptr::null_mut();
    };
    cp.path_buf.resize(len, 0);
    cp.path_buf.as_mut_ptr()
}

/// Allocate writable buffer for file source UTF-8 bytes.
///
/// # Safety
/// `ptr` must be null or a valid pointer returned by `cp_create`.
#[no_mangle]
pub unsafe extern "C" fn cp_alloc_source(ptr: *mut WasmPulse, len: usize) -> *mut u8 {
    let Some(cp) = ptr.as_mut() else {
        return ptr::null_mut();
    };
    cp.src_buf.resize(len, 0);
    cp.src_buf.as_mut_ptr()
}

/// Analyze the uploaded `(path_buf, src_buf)` file and add it to the current batch.
/// Returns `1` if recognized as a supported language, `0` if skipped.
///
/// # Safety
/// `ptr` must be null or a valid pointer returned by `cp_create`.
#[no_mangle]
pub unsafe extern "C" fn cp_push_file(ptr: *mut WasmPulse) -> u32 {
    let Some(cp) = ptr.as_mut() else {
        return 0;
    };
    let path = String::from_utf8_lossy(&cp.path_buf);
    let src = String::from_utf8_lossy(&cp.src_buf);
    if let Some(metrics) = analyze_source(&path, &src) {
        cp.files.push(metrics);
        1
    } else {
        0
    }
}

/// Generate report into `out_buf`: `mode = 0` JSON, `1` Markdown, `2` SVG Badge.
///
/// # Safety
/// `ptr` must be null or a valid pointer returned by `cp_create`.
#[no_mangle]
pub unsafe extern "C" fn cp_build_report(ptr: *mut WasmPulse, mode: u32) -> usize {
    let Some(cp) = ptr.as_mut() else {
        return 0;
    };
    let report = aggregate_report(cp.files.clone(), 12);
    let rendered = match mode {
        1 => format_markdown(&report),
        2 => render_svg_badge(&report),
        _ => format_json(&report, 0.0),
    };
    cp.out_buf = rendered.into_bytes();
    cp.out_buf.len()
}

/// Pointer to `out_buf`.
///
/// # Safety
/// `ptr` must be null or a valid pointer returned by `cp_create`.
#[no_mangle]
pub unsafe extern "C" fn cp_output_ptr(ptr: *const WasmPulse) -> *const u8 {
    match ptr.as_ref() {
        Some(cp) => cp.out_buf.as_ptr(),
        None => ptr::null(),
    }
}

/// Byte length of `out_buf`.
///
/// # Safety
/// `ptr` must be null or a valid pointer returned by `cp_create`.
#[no_mangle]
pub unsafe extern "C" fn cp_output_len(ptr: *const WasmPulse) -> usize {
    ptr.as_ref().map_or(0, |cp| cp.out_buf.len())
}

/// Free a WASM handle allocated by `cp_create`.
///
/// # Safety
/// `ptr` must be null or a valid pointer returned by `cp_create` that has not already been freed.
#[no_mangle]
pub unsafe extern "C" fn cp_destroy(ptr: *mut WasmPulse) {
    if !ptr.is_null() {
        drop(Box::from_raw(ptr));
    }
}
