use crate::kernel::{Kernel, Layer, DEMO_SEED};
use std::alloc::{alloc as heap_alloc, dealloc as heap_dealloc, Layout};
use std::sync::Mutex;

static KERNEL: Mutex<Option<Kernel>> = Mutex::new(None);

fn pack(ptr: *const u8, len: usize) -> u64 {
    ((ptr as u64) << 32) | (len as u64 & 0xffff_ffff)
}

fn write_string(s: &str) -> u64 {
    let bytes = s.as_bytes();
    let ptr = alloc(bytes.len() as u32);
    if !bytes.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len()); }
    }
    pack(ptr, bytes.len())
}

#[no_mangle]
pub extern "C" fn alloc(len: u32) -> *mut u8 {
    let size = (len as usize).max(1);
    let layout = Layout::from_size_align(size, 1).expect("layout");
    unsafe { heap_alloc(layout) }
}

#[no_mangle]
pub extern "C" fn dealloc(ptr: *mut u8, len: u32) {
    if ptr.is_null() { return; }
    let size = (len as usize).max(1);
    let layout = Layout::from_size_align(size, 1).expect("layout");
    unsafe { heap_dealloc(ptr, layout) }
}

#[no_mangle]
pub extern "C" fn kernel_boot() -> u64 {
    let record = {
        let mut guard = KERNEL.lock().expect("kernel lock");
        let kernel = Kernel::boot(DEMO_SEED);
        let record = kernel.boot_record();
        *guard = Some(kernel);
        record
    };
    write_string(&record)
}

#[no_mangle]
pub extern "C" fn kernel_token(layer: u32) -> u64 {
    let body = {
        let guard = KERNEL.lock().expect("kernel lock");
        match guard.as_ref() {
            None => r#"{"ok":false,"error":"kernel is not booted"}"#.to_string(),
            Some(kernel) => match Layer::from_code(layer) {
                None => r#"{"ok":false,"error":"unknown layer"}"#.to_string(),
                Some(layer) => {
                    let token = kernel.token(layer).unwrap_or("");
                    format!("{{\"ok\":true,\"layer\":\"{}\",\"token\":\"{token}\"}}", layer.as_str())
                }
            },
        }
    };
    write_string(&body)
}

#[no_mangle]
pub extern "C" fn dispatch(ptr: *const u8, len: u32) -> u64 {
    let owned = if ptr.is_null() || len == 0 {
        String::new()
    } else {
        let slice = unsafe { std::slice::from_raw_parts(ptr, len as usize) };
        String::from_utf8_lossy(slice).into_owned()
    };
    let response = {
        let mut guard = KERNEL.lock().expect("kernel lock");
        match guard.as_mut() {
            None => r#"{"v":1,"id":"","ok":false,"error":{"code":"invariant","detail":"kernel is not booted"},"state_hash":"","result":{}}"#.to_string(),
            Some(kernel) => kernel.dispatch_json(&owned),
        }
    };
    write_string(&response)
}
