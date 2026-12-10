use sysinfo::{Disk, DiskUsage, Disks, System};

pub struct DiskInfo {   
    pub name: String,
    pub mount_point: String,
    pub total_space: u64,
    pub available_space: u64,
    pub file_system: String,
    pub usage: DiskUsage
}

impl DiskInfo{
    pub fn set_usage(&mut self, usage: DiskUsage) {
        self.usage = usage;
    }
}

impl std::fmt::Debug for DiskInfo{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DiskInfo")
        .field("name", &self.name)
        .field("mount point", &self.mount_point)
        .field("total space", &self.total_space)
        .field("available space", &self.available_space)
        .field("file system", &self.file_system)
        .finish()
    }
}


pub struct DiskMon{
    pub rl_disks: Vec<DiskInfo>,
    sys_disks: Disks,
}

impl DiskMon{
    pub fn new() -> Self{
        let sys_disks = Disks::new_with_refreshed_list().expect("couldn't find disks");
        let mut rl_disks = Vec::new();

        for disk in sys_disks.iter(){
        let mount_str = disk.mount_point().to_string_lossy();
        if mount_str.starts_with("/var/lib/docker") || mount_str.starts_with("/boot/efi") {
        continue; 
        }
        rl_disks.push(DiskInfo{
            name: disk.name().to_string_lossy().to_string(),
            mount_point: mount_str.to_string(),
            total_space: disk.total_space(),
            available_space: disk.available_space(),
            file_system: disk.file_system().to_string_lossy().to_string(),
            usage: disk.usage(),
        });
    }
        Self { rl_disks, sys_disks }
        
    }

    pub fn update_dynamic(&mut self){
            self.sys_disks.refresh(false);
        for disk in self.rl_disks.iter_mut(){
            if let Some(real_disk) = self
                .sys_disks
                .iter()
                .find(|d| d.mount_point().to_string_lossy() == disk.mount_point)
            {
                disk.set_usage(real_disk.usage());
            }

        }
    }
    }



pub struct App {
    pub running: bool,
    pub sys: System,
    pub cpu_usage: Vec<f32>,
    pub ram_used: u64,
    pub system_name: String,
    pub kernel_version: String,
    pub os_version: String,
    pub host_name: String,
    pub core_count: usize,
    pub cpu_model: String,
    pub cpu_architecture: String,
    pub total_ram: u64,
    pub username: String,
    pub shell: String,
    pub disks: DiskMon
}