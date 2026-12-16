//! 供 MinGW 链接的 MSVC 版 WebView2LoaderStatic.lib 使用的最小 C++ 运行库符号。

use std::ffi::c_void;

extern "C" {
    fn malloc(size: usize) -> *mut c_void;
    fn free(ptr: *mut c_void);
}

#[export_name = "?nothrow@std@@3Unothrow_t@1@B"]
pub static MSVC_STD_NOTHROW: [u8; 8] = [0; 8];

#[export_name = "??2@YAPEAX_K@Z"]
pub unsafe extern "C" fn msvc_new(size: usize) -> *mut c_void {
    malloc(size.max(1))
}

#[export_name = "??2@YAPEAX_KAEBUnothrow_t@std@@@Z"]
pub unsafe extern "C" fn msvc_new_nothrow(size: usize, _nothrow: *const c_void) -> *mut c_void {
    malloc(size.max(1))
}

#[export_name = "??3@YAXPEAX@Z"]
pub unsafe extern "C" fn msvc_delete(ptr: *mut c_void) {
    free(ptr);
}

#[export_name = "??_U@YAPEAX_K@Z"]
pub unsafe extern "C" fn msvc_new_array(size: usize) -> *mut c_void {
    malloc(size.max(1))
}

#[export_name = "??_V@YAXPEAX@Z"]
pub unsafe extern "C" fn msvc_delete_array(ptr: *mut c_void) {
    free(ptr);
}
