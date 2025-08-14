use dioxus::desktop::tao::platform::macos::WindowExtMacOS;
use dioxus::desktop::tao::{
    event_loop::EventLoopBuilder,
    platform::macos::{ActivationPolicy, EventLoopExtMacOS, WindowBuilderExtMacOS},
};
use dioxus::desktop::trayicon::menu::{Menu, MenuItem};
use dioxus::desktop::trayicon::{Icon, TrayIconBuilder};
use dioxus::desktop::{use_global_shortcut, window, DesktopService, WindowBuilder};
use dioxus::desktop::{use_tray_menu_event_handler, Config};
use dioxus::prelude::*;

use std::rc::Rc;

const MAIN_CSS: Asset = asset!("/assets/main.css");

fn init_window() -> WindowBuilder {
    dioxus::desktop::tao::window::WindowBuilder::new()
        .with_resizable(false)
        .with_transparent(true)
        .with_decorations(false)
        .with_always_on_top(true)
        .with_has_shadow(false)
        .with_content_protection(true)
}

#[allow(deprecated)]
fn macos_window_config(main_window: &Rc<DesktopService>) {
    #[cfg(target_os = "macos")]
    use cocoa::appkit::{NSMainMenuWindowLevel, NSWindow, NSWindowCollectionBehavior};
    use cocoa::base::id;
    let ns_win = main_window.ns_window() as id;
    unsafe {
        ns_win.setLevel_(((NSMainMenuWindowLevel + 1) as u64).try_into().unwrap());
        ns_win.setCollectionBehavior_(
            NSWindowCollectionBehavior::NSWindowCollectionBehaviorCanJoinAllSpaces,
        );
    }

}

fn main() {
    let mut event_loop = EventLoopBuilder::with_user_event().build();
    event_loop.set_activation_policy(ActivationPolicy::Accessory);

    let window_ = init_window();
    LaunchBuilder::new()
        .with_cfg(
            Config::new()
                .with_window(window_)
                .with_event_loop(event_loop)
                .with_disable_context_menu(true),
        )
        .launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: MAIN_CSS }
    }
}

