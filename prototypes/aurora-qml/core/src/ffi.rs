use crate::{apply_json, AuroraCore};
use std::ffi::{CStr, CString};
use std::os::raw::c_char;

#[no_mangle]
pub extern "C" fn aurora_core_new() -> *mut AuroraCore {
    Box::into_raw(Box::new(AuroraCore::new()))
}

#[no_mangle]
/// # Safety
/// `handle` must be a valid pointer returned by `aurora_core_new`.
pub unsafe extern "C" fn aurora_core_free(handle: *mut AuroraCore) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

#[no_mangle]
/// # Safety
/// `handle` must be valid. `cmd_json` must be a valid C string. `out_json` must be writable.
pub unsafe extern "C" fn aurora_core_apply_json(
    handle: *mut AuroraCore,
    cmd_json: *const c_char,
    out_json: *mut *mut c_char,
) -> i32 {
    if handle.is_null() || cmd_json.is_null() || out_json.is_null() {
        return -1;
    }
    let core = &mut *handle;
    let cmd = match CStr::from_ptr(cmd_json).to_str() {
        Ok(s) => s,
        Err(_) => return -2,
    };
    match apply_json(core, cmd) {
        Ok(s) => match CString::new(s) {
            Ok(c) => {
                *out_json = c.into_raw();
                0
            }
            Err(_) => -3,
        },
        Err(_) => -4,
    }
}

#[no_mangle]
/// # Safety
/// `handle` must be valid. `out_json` must be writable.
pub unsafe extern "C" fn aurora_core_check_services(
    handle: *mut AuroraCore,
    out_json: *mut *mut c_char,
) -> i32 {
    if handle.is_null() || out_json.is_null() { return -1; }
    let core = &mut *handle;
    let s = crate::check_services_flow(core);
    match CString::new(s) {
        Ok(c) => { *out_json = c.into_raw(); 0 }
        Err(_) => -3,
    }
}

#[no_mangle]
/// # Safety
/// `handle` must be valid. `out_json` must be writable.
pub unsafe extern "C" fn aurora_core_refresh_kernel_status(
    handle: *mut AuroraCore,
    out_json: *mut *mut c_char,
) -> i32 {
    if handle.is_null() || out_json.is_null() { return -1; }
    let core = &mut *handle;
    let s = crate::refresh_kernel_status_flow(core);
    match CString::new(s) {
        Ok(c) => { *out_json = c.into_raw(); 0 }
        Err(_) => -3,
    }
}

#[no_mangle]
/// # Safety
/// `s` must be a pointer returned by `aurora_core_apply_json`.
pub unsafe extern "C" fn aurora_string_free(s: *mut c_char) {
    if !s.is_null() {
        drop(CString::from_raw(s));
    }
}
