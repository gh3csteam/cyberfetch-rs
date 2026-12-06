use sysinfo::System;

pub struct DiskInfo {   
    pub name: String,
    pub mount_point: String,
    pub total_space: u64,
    pub available_space: u64,
}

impl std::fmt::Debug for DiskInfo{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DiskInfo")
        .field("name", &self.name)
        .field("mount_point", &self.mount_point)
        .field("total_space", &self.total_space)
        .field("available_space", &self.available_space)
        .finish()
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
    pub disks: Vec<DiskInfo>,
}