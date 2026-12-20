mod format;
mod gpu;
mod graph;
mod ui;

use adw::prelude::*;
use gtk::glib;
use libadwaita as adw;

fn main() -> glib::ExitCode {
    let app = adw::Application::builder()
        .application_id("io.github.eluzaridze.EluMonitor")
        .build();
    app.connect_activate(ui::build_ui);
    app.run()
}
