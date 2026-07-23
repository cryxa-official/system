
use sysinfo::System;

fn main() {
    let sys = System::new_all();
    println!("total_memory {}", sys.total_memory());
    println!("total_swap {}", sys.total_swap());
    println!("free_memory {}", sys.free_memory());
    println!("free_swap {}", sys.free_swap());
    println!("global_cpu_usage {}", sys.global_cpu_usage());
    println!("available_memory {}", sys.available_memory());

    println!("boot_time {:?}", System::boot_time());
    println!("cpu_arch {:?}", System::cpu_arch());
    println!("cgroup_limits {:?}", System::cgroup_limits(&sys));
    println!("physical_core_count {:?}", System::physical_core_count());
    println!("cpus {:?}", System::cpus(&sys));
    println!("distribution_id {:?}", System::distribution_id());
    println!("load_average {:?}", System::load_average());
    println!("os_version {:?}", System::os_version());
    println!("long_os_version {:?}", System::long_os_version());
    println!("kernel_long_version {:?}", System::kernel_long_version());
    println!("kernel_version {:?}", System::kernel_version());
    println!("distribution_id_like {:?}", System::distribution_id_like());
    println!("host_name {:?}", System::host_name());
    println!("open_files_limit {:?}", System::open_files_limit());
    explication();
}

fn explication() {
    let explication = r"
    comme vous pouvez le voir c'est assez simple de faire son propre monotoring system Linux tout comme windows
    ce qui est bien avec Rust et ca commu fondé c'est les long resulta de leurs lib longuement travaillé";
    println!("{}", explication);
    lib();
}

fn lib() {
    let lib = r"sysinfo = 0.39.6";
    println!("{}", lib);
}
