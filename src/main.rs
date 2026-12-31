#![windows_subsystem = "windows"]

use lister::infrastructure::updater::app_updater::self_update;
use lister::ui::app::ListerApp;
use lister::ui::app_factory::create;

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
compile_error!("This application only supports Linux, macOS and Windows");

fn main() -> iced::Result {
    unsafe {
        std::env::set_var("WGPU_POWER_PREF", "low");
    }

    self_update();

    iced::application(
        || ListerApp::new(create()),
        ListerApp::update,
        ListerApp::view,
    )
    .subscription(ListerApp::subscription)
    .title(ListerApp::title)
    .window(ListerApp::window())
    .run()
}
