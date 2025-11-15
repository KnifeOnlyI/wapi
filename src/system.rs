use std::ffi::CString;
use windows::core::{Error, HRESULT, PCSTR};
use windows::Win32::Foundation::{FARPROC, HMODULE};
use windows::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};

/// Load a library into the address space of the calling process.
///
/// # Arguments
/// library_name - A pointer to a null-terminated string that specifies the name of the library.
///
/// # Returns
/// If the function succeeds, the return value is a handle to the library.
pub fn load_library(library_name: &str) -> Result<HMODULE, Error> {
    let c_string =
        CString::new(library_name).expect("library_name must not contain interior null bytes");

    unsafe { GetModuleHandleA(PCSTR(c_string.as_ptr() as _)) }
}

/// Retrieves the address of an exported function or variable from the specified library (a DLL).
///
/// # Arguments
/// library_handle - A handle to the library that contains the function or variable.
/// proc_name - The function or variable name, or the function's ordinal value.
///
/// # Returns
/// If the function succeeds, the return value is the address of the exported function or variable.
pub fn get_proc_address(library_handle: HMODULE, proc_name: &str) -> Result<FARPROC, HRESULT> {
    let c_string = CString::new(proc_name).expect("proc_name must not contain interior null bytes");

    let func_address = unsafe { GetProcAddress(library_handle, PCSTR(c_string.as_ptr() as _)) };

    if func_address.is_none() {
        Err(HRESULT::from_thread())
    } else {
        Ok(func_address)
    }
}
