use crate::model::{
    App, DiskInfo
};



// pub fn all_disks() -> Vec<DiskInfo>{
//     let mut all_disks: Vec<DiskInfo> = Vec::new();

//     for disk in sysinfo::Disks::{
//         let mount_str = disk.mount_point().to_string_lossy();
//         if mount_str.starts_with("/var/lib/docker") || mount_str.starts_with("/boot/efi") {
//         continue; 
//         }
//         all_disks.push(DiskInfo{
//             name: disk.name().to_string_lossy().to_string(),
//             mount_point: mount_str.to_string(),
//             total_space: disk.total_space(),
//             available_space: disk.available_space(),
//         });  
        
//     }
//     all_disks
//     }


pub fn real_disks() -> Vec<DiskInfo>{
    let mut real_disks: Vec<DiskInfo> = Vec::new();

    for disk in sysinfo::Disks::new_with_refreshed_list().expect("couldn't find disks").iter(){
        let mount_str = disk.mount_point().to_string_lossy();
        if mount_str.starts_with("/var/lib/docker") || mount_str.starts_with("/boot/efi") {
        continue; 
        }
        real_disks.push(DiskInfo{
            name: disk.name().to_string_lossy().to_string(),
            mount_point: mount_str.to_string(),
            total_space: disk.total_space(),
            available_space: disk.available_space(),
            file_system: disk.file_system().to_string_lossy().to_string(),

        });
        
    }
    real_disks
    }
