// The Flux Core Standard Library (Prelude)

// The foundational Option type
enum Option<T> {
    Some(val: T),
    None,
}

// The foundational Result type
enum Result<T, E> {
    Ok(val: T),
    Err(err: E),
}

// === I/O ===
fn print(val: Int) {}
fn print_int(val: Int) {}
fn read_int() -> Int { return 0 }
fn read_line() -> Int { return 0 }

// === String ===
fn str(val: Int) -> Int { return 0 }
fn len(val: Int) -> Int { return 0 }

// === System Monitor ===
fn sys_hostname() -> Int { return 0 }
fn sys_uptime() -> Int { return 0 }
fn sys_mem_total() -> Int { return 0 }
fn sys_mem_free() -> Int { return 0 }
fn sys_mem_available() -> Int { return 0 }
fn sys_mem_used() -> Int { return 0 }
fn sys_swap_total() -> Int { return 0 }
fn sys_swap_free() -> Int { return 0 }
fn sys_cpu_count() -> Int { return 0 }
fn sys_cpu_model() -> Int { return 0 }
fn sys_load_avg() -> Int { return 0 }
fn sys_process_count() -> Int { return 0 }
fn sys_kernel() -> Int { return 0 }
fn sys_disk_total() -> Int { return 0 }
fn sys_disk_free() -> Int { return 0 }

// === Utilities ===
fn sleep(ms: Int) {}
fn clear() {}
fn exit(code: Int) {}
