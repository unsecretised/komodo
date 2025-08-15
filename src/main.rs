use std::time::{Duration, Instant};
use std::io::Cursor;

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

use rodio::{Decoder, OutputStream, Sink};

use std::rc::Rc;

const MAIN_CSS: Asset = asset!("/assets/main.css");

fn init_window() -> WindowBuilder {
    dioxus::desktop::tao::window::WindowBuilder::new()
        .with_resizable(false)
        .with_transparent(true)
        .with_decorations(false)
        .with_always_on_top(true)
        .with_has_shadow(false)
        .with_movable_by_window_background(true)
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

fn load_icon(bytes: &[u8]) -> Icon {
    let image = image::load_from_memory(bytes).expect("Invalid image format");
    let image = image.into_rgba8(); // Convert to RGBA8 format

    let (width, height) = image.dimensions();
    let rgba = image.into_raw(); // Raw RGBA bytes

    Icon::from_rgba(rgba, width, height).expect("Failed to create Icon")
}

#[component]
fn App() -> Element {
    let menu = Menu::new();
    let quit_item = MenuItem::with_id("quit", "Quit", true, None);

    let icon = load_icon(include_bytes!("../assets/icon.png"));
    menu.append(&quit_item).expect("Failed to append");

    // Create tray icon
    let builder = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("KomoDo")
        .with_icon(icon);

    provide_context(builder.build().expect("tray icon builder failed"));

    macos_window_config(&window());

    use_tray_menu_event_handler(move |event| match event.id.0.as_str() {
        "quit" => {
            std::process::exit(0);
        }
        _ => {}
    });

    let mut visibility = use_signal(|| 0);

    _ = use_global_shortcut("cmd+;", move || {
        visibility.set(visibility() + 1);

        if visibility() % 2 == 0 {
            let window = window();
            let is_visible = window.is_visible();

            if is_visible {
                window.set_focus();
            }

            window.set_visible(!is_visible);
        }
    });
    let mut end_time = use_signal(|| None::<Instant>);
    let mut remaining = use_signal(|| Duration::from_secs(25 * 60)); // actual countdown

    // Inputs for editing
    let mut hours_input = use_signal(|| 0u64);
    let mut minutes_input = use_signal(|| 25u64);
    let mut seconds_input = use_signal(|| 0u64);
    let mut break_mode = use_signal(|| false);
    let mut reset_end = use_signal(|| false);
    let mut focus_content = use_signal(|| "".to_string());

    let mut playing = use_signal(|| false);

    // Update timer every second
    use_future(move || {
        let mut remaining = remaining.clone();
        async move {
            loop {
                if reset_end() {
                    end_time.set(None);
                    playing.set(false);
                    playing.set(true);
                }
                if let Some(end) = end_time() {
                    reset_end.set(false);
                    let now = Instant::now();
                    if now < end {
                        remaining.set(end - now);
                    } else {
                        window().set_visible(true);
                        visibility.set(visibility() + 1);
                        std::thread::spawn(|| {
                            let (_stream, handle) =
                                OutputStream::try_default().expect("No output stream available");
                            let sink = Sink::try_new(&handle).expect("Failed to create sink");

                            // Open your audio file
                            let file_bytes = include_bytes!("../assets/beeping.mp3");

                            // wrap bytes in a Cursor so it implements Read + Seek
                            let cursor = Cursor::new(file_bytes.as_ref());

                            // decode to a rodio source
                            let source = Decoder::new(cursor).expect("Error decoding audio");
                            sink.set_volume(1.0);

                            // Play it
                            sink.append(source);
                            sink.set_volume(1.0);
                            std::thread::sleep(Duration::from_millis(3900));
                        });
                        // Timer finished → switch mode
                        if !break_mode() {
                            // Start break
                            let break_duration = Duration::from_secs(5 * 60);
                            remaining.set(break_duration);
                            end_time.set(Some(
                                Instant::now() + break_duration + Duration::from_secs(1),
                            ));
                            break_mode.set(true);
                        } else {
                            // Back to work
                            let work_duration = Duration::from_secs(
                                hours_input() * 3600 + minutes_input() * 60 + seconds_input(),
                            );
                            remaining.set(work_duration);
                            end_time.set(Some(
                                Instant::now() + work_duration + Duration::from_secs(1),
                            ));
                            break_mode.set(false);
                        }
                    }
                }
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
        }
    });

    let hours = remaining().as_secs() / 3600;
    let minutes = remaining().as_secs() / 60;
    let seconds = remaining().as_secs() % 60;

    rsx! {
        link { rel: "stylesheet", href: MAIN_CSS }

        div { class: "app-container",
            div {
                class: "timer-card",
                    h1 { class : "title-main", "Start focusing {focus_content}"}
                    input { class: "title",
                        spellcheck: false,
                        autocomplete: false,
                        autocapitalize: false,
                        placeholder: "Your focus...",
                        oninput: move |input| {
                            if !input.value().trim().is_empty() {
                                focus_content.set(format!("on {}", input.value()))
                            } else {
                                focus_content.set(String::new())
                            }
                        }
                    }

                if !playing() {
                    div { class: "time-inputs",

                    if minutes >= 60 {
                        input {
                            class: "timer-input",
                            r#type: "number",
                            min: "0",
                            max: "24",
                            value: "{hours_input}",
                            oninput: move |ev| {
                                if let Ok(val) = ev.value().parse::<u64>() {
                                    hours_input.set(val);
                                    remaining.set(Duration::from_secs(val * 3600 + *seconds_input.read()));
                                }
                            }
                        },
                        span { " : " }

                    }
                    input {
                        class: "timer-input",
                        r#type: "number",
                        min: "0",
                        max: "59",
                        value: "{minutes_input}",
                        oninput: move |ev| {
                            if let Ok(val) = ev.value().parse::<u64>() {
                                if val >= 60 {
                                    hours_input.set(val / 60)
                                }
                                minutes_input.set(val % 60);
                                remaining.set(Duration::from_secs(val * 60 + *seconds_input.read()));
                            }
                        }
                    },
                    span { " : " }
                    input {
                        class: "timer-input",
                        r#type: "number",
                        min: "0",
                        max: "59",
                        value: "{seconds_input}",
                        oninput: move |ev| {
                            if let Ok(val) = ev.value().parse::<u64>() {
                                seconds_input.set(val);
                                if val >= 60 {
                                    minutes_input.set(val / 60)
                                }
                                seconds_input.set(val % 60);
                                remaining.set(Duration::from_secs(*minutes_input.read() * 60 + val));
                            }
                        }
                    }
                    }
                } else {
                    p { class: "timer-display", "{hours:02}:{minutes:02}:{seconds:02}" }
                }


                div { class: "button-row",
                    if !playing() {
                        button {
                            class: "btn start",
                            onclick: move |_| {
                                playing.set(true);
                                if end_time().is_none() {
                                    end_time.set(Some(Instant::now() + *remaining.read()));
                                }
                            },
                            "Start"
                        }
                    }
                    else {
                        button {
                            class: "btn pause",
                            onclick: move |_| {
                                playing.set(false);
                                end_time.set(None);
                            },
                            "Stop"
                        }
                    }
                    button {
                        class: "btn reset",
                        onclick: move |_| {
                            playing.set(false);
                            end_time.set(None);
                            remaining.set(Duration::from_secs((hours_input() * 3600) + (minutes_input() * 60) + seconds_input()));
                        },
                        "Reset"
                    }
                }
            }
        }
    }
}
