
use sysinfo::System;

fn main() {
    let sys = System::new_all();
    println!("total_memory {}", sys.total_memory());
    println!("total_swap {}", sys.total_swap());
    println!("free_memory {}", sys.free_memory());
    println!("free_swap {}", sys.free_swap());
    println!("global_cpu_usage {}", sys.global_cpu_usage());
    println!("available_memory {}", sys.available_memory());

    println!("{:?}", System::boot_time());
    println!("{:?}", System::cpu_arch());
    println!("{:?}", System::cgroup_limits(&sys));
    println!("{:?}", System::physical_core_count());
    println!("{:?}", System::cpus(&sys));
    println!("{:?}", System::distribution_id());
    println!("{:?}", System::load_average());
    println!("{:?}", System::os_version());
    println!("{:?}", System::long_os_version());
    println!("{:?}", System::kernel_long_version());
    println!("{:?}", System::kernel_version());
    println!("{:?}", System::distribution_id_like());
    println!("{:?}", System::host_name());
    println!("{:?}", System::open_files_limit());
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