#[macro_use]
extern crate glium;
extern crate image;

use vertexa_rs::platform::app::App;

fn main() {
    let mut app = App::new();
    app.run();
}