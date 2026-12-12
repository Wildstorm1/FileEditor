/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

mod ui;
mod pdfs;

use std::borrow::Cow;
use std::cell::RefCell;
use gpui_kit::{ App, Application, AppContext, ApplicationHandle, WindowOptions, application, init, open_window };
use gpui_kit::assets::{ icon_assets };
use gpui_kit::component::{ Theme, ThemeMode, ThemeRegistry, ThemeSet };
use ui::MainShell;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

thread_local! {
    static APPLICATION: RefCell<Option<ApplicationHandle>> = const { RefCell::new(None) };
}

fn apply_theme(
    mode: ThemeMode,
    name: Option<&str>,
    source_json: Option<&str>,
    cx: &mut App
) {
    let registry = ThemeRegistry::global(cx);

    let source_config = source_json
        .and_then(|json| serde_json::from_str::<ThemeSet>(json).ok())
        .and_then(|set| {
            set.themes
                .into_iter()
                .find(|theme| Some(theme.name.as_ref()) == name)
        })
        .map(std::rc::Rc::new);

    let config = source_config
        .or_else(|| name.and_then(|name| registry.themes().get(name).cloned()))
        .unwrap_or_else(|| match mode {
            ThemeMode::Dark => registry.default_dark_theme().clone(),
            ThemeMode::Light => registry.default_light_theme().clone(),
        });

    Theme::update(cx, |theme| {
        theme.apply_config(&config);
        theme.font_family = "Inter Variable".into();
        theme.mono_font_family = "JetBrains Mono".into();
    });
}

#[cfg(target_family = "wasm")]
fn web_application() -> Application {
    use gpui_kit::web::{ CanvasFontFallback, WebBackendPreference, WebPlatform };
    use std::rc::Rc;
    use std::sync::Arc;

    let platform = Rc::new(WebPlatform::new_with_backend_and_font_fallback(
        false,
        WebBackendPreference::Auto,
        CanvasFontFallback::EmojiAndCjk,
    ));
    let http_client = Arc::new(platform.fetch_http_client());
    Application::with_platform(platform).with_http_client(http_client)
}

pub fn start_app() {
    let app;

    #[cfg(not(target_family = "wasm"))]
    {
        app = application().with_assets(AppAssets);
    }

    #[cfg(target_family = "wasm")]
    {
        gpui_kit::platform::web_init();
        app = web_application().with_assets(AppAssets);
    }

    icon_assets!(AppAssets, [
        Building2, FilePlusCorner, Files, Maximize, Minimize, File, Close, Plus
    ]);

    let launch = move |cx: &mut App| {
        init(cx);

        let ui_font = Cow::Borrowed(
            include_bytes!("../fonts/Inter-Regular.ttf").as_slice()
        );
        let cjk_font = Cow::Borrowed(
            include_bytes!("../fonts/NotoSansSC-Regular-subset.ttf").as_slice()
        );
        let jetbrains_mono = Cow::Borrowed(
            include_bytes!("../fonts/JetBrainsMono-Regular.ttf").as_slice()
        );
        let system_font = Cow::Borrowed(
            include_bytes!("../fonts/IBMPlexSans-Regular.ttf").as_slice()
        );

        cx.text_system()
            .add_fonts(vec![ui_font, cjk_font, jetbrains_mono, system_font])
            .expect("Failed to load fonts");

        apply_theme(
            ThemeMode::Dark,
            None,
            None,
            cx
        );

        open_window(
            WindowOptions::default(),
            cx,
            |_, cx| { cx.new(|cx| MainShell::new(cx)) }
        ).detach();

        cx.activate(true);
    };

    #[cfg(target_family = "wasm")]
    APPLICATION.with(|application| {
        *application.borrow_mut() = Some(app.run_embedded(launch));
    });

    #[cfg(not(target_family = "wasm"))]
    app.run(launch);
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn run() {
    start_app();
}