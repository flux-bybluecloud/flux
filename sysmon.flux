// ╔══════════════════════════════════════════╗
// ║   Flux System Monitor v1.0               ║
// ║   A simple Linux system monitor          ║
// ╚══════════════════════════════════════════╝

fn format_uptime(total_secs: Int) -> Int {
    let hours = total_secs / 3600
    let mins = (total_secs - hours * 3600) / 60
    print("  Uptime:      " + str(hours) + "h " + str(mins) + "m")
    return 0
}

fn print_header() {
    print("╔══════════════════════════════════════════╗")
    print("║       ⚡ Flux System Monitor ⚡          ║")
    print("╚══════════════════════════════════════════╝")
    print("")
}

fn print_cpu_info() {
    print("🖥  CPU")
    print("  Model:       " + sys_cpu_model())
    print("  Cores:       " + str(sys_cpu_count()))
    let load = sys_load_avg()
    let load_whole = load / 100
    let load_frac = load - load_whole * 100
    print("  Load Avg:    " + str(load_whole) + "." + str(load_frac))
    print("")
}

fn print_memory_info() {
    let total = sys_mem_total() / 1024
    let used = sys_mem_used() / 1024
    let free = sys_mem_available() / 1024

    print("💾  Memory")
    print("  Total:       " + str(total) + " MB")
    print("  Used:        " + str(used) + " MB")
    print("  Available:   " + str(free) + " MB")

    if (total > 0) {
        let percent = (used * 100) / total
        print("  Usage:       " + str(percent) + "%")
    }

    let swap_total = sys_swap_total() / 1024
    let swap_free = sys_swap_free() / 1024
    let swap_used = swap_total - swap_free
    print("  Swap:        " + str(swap_used) + " / " + str(swap_total) + " MB")
    print("")
}

fn print_disk_info() {
    let total = sys_disk_total()
    let free = sys_disk_free()
    let used = total - free

    print("💿  Disk (/)")
    print("  Total:       " + str(total) + " MB")
    print("  Used:        " + str(used) + " MB")
    print("  Free:        " + str(free) + " MB")

    if (total > 0) {
        let percent = (used * 100) / total
        print("  Usage:       " + str(percent) + "%")
    }
    print("")
}

fn print_system_info() {
    print("🐧  System")
    print("  Hostname:    " + sys_hostname())
    print("  Kernel:      " + sys_kernel())
    format_uptime(sys_uptime())
    print("  Processes:   " + str(sys_process_count()))
    print("")
}

fn main() {
    clear()
    print_header()
    print_system_info()
    print_cpu_info()
    print_memory_info()
    print_disk_info()
    print("Powered by Flux ⚡")
    return 0
}
