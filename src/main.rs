pub mod app;
pub mod info_collection;
pub mod model;
use model::{
    App
};

fn main(){
    let mut _app = App::new();
    let mut terminal = ratatui::init();
    let _ = _app.run(& mut terminal);

}