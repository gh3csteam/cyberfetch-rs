use crate::app::{
    event
};
use crate::model::{
    App,
    DiskMon
};
use sysinfo::{
    Components,
    Disks,
    Networks,
    System,
};

pub fn update_data(app: &mut App){  
    //refresh sys
   app.sys.refresh_all();

   //ram info 
   app.ram_used = app.sys.used_memory();

   //cpu info
   app.sys.refresh_cpu_all();
   app.cpu_usage = app.sys.cpus().iter().map(|f| f.usage()).collect();

   //disks info
   app.disks.update_dynamic();
}