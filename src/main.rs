//! UMLCraft: a UML modeler that reads and writes StarUML .mdj project files.
//! Start-up: window, fonts, theme, a file to open and the `--screenshot <file.png>` option.

// no console window next to the app on Windows (release builds)
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod align;
mod api;
mod app;
mod bpmn;
mod bpmn_draw;
mod aws;
mod azure;
mod c4;
mod communication;
mod cli;
mod dialogs;
mod clipboard;
mod codegen;
mod cloud;
mod ejs;
mod colorvars;
mod erd;
mod exec;
mod export;
mod find;
mod flowchart;
mod fonts;
mod gcp;
mod fragment;
mod generate;
mod html;
mod layout;
mod macos;
mod markdown;
mod merge;
mod mermaid;
mod mermaid_kinds;
mod mermaid_sequence;
mod mcp;
mod canvas;
mod icons;
mod input;
mod js;
mod jsregex;
mod keymap;
mod meta;
mod model;
mod notations;
mod overview;
mod palette;
mod parse;
mod pdf;
mod pdf_font;
mod picture;
mod picker;
mod prefs;
mod quickedit;
mod related;
mod relview;
mod render;
mod selector;
mod sequence;
mod splitter;
mod staruml_v1;
mod style;
mod sysml;
mod tags;
mod templates;
mod thumbs;
mod timing;
mod ui;
mod update;
mod validate;
mod views;
mod window;
mod wireframe;
mod xmi;
#[cfg(test)]
mod tests;

use egui::{FontData, FontDefinitions, FontFamily};
use std::path::PathBuf;
use std::sync::Arc;

/// The original's diagram font face (View font "Arial;13;0", core.js:1475).
const DIAGRAM_FONT: &str = "Arial";

fn first_existing(paths: &[&str]) -> Option<Vec<u8>> {
    paths.iter().find_map(|p| std::fs::read(p).ok())
}

/// The first of these files for a style: for an italic one, the first that is italic (fontconfig
/// answers an italic request with an upright face when there is none), else the first that exists,
/// with true to say it is upright.
fn pick_face(paths: &[&str], italic: bool) -> Option<(Vec<u8>, bool)> {
    let mut upright = None;
    for b in paths.iter().filter_map(|p| std::fs::read(p).ok()) {
        if !italic || fonts::is_italic(&b, 0) {
            return Some((b, false));
        }
        upright.get_or_insert(b);
    }
    upright.map(|b| (b, true))
}

/// Diagram text uses an Arial-compatible face (the original's default font is Arial 13);
/// the panels use a Source-Sans-like UI face when one is installed.
/// The face the system gives for a font request, the way the original's engine resolves the
/// diagram font "Arial" on Linux (through fontconfig; MECHANICS.md "Runtime"). `None` without fontconfig.
pub(crate) fn system_font(pattern: &str) -> Option<String> {
    let out = std::process::Command::new("fc-match").args(["-f", "%{file}", pattern]).output().ok()?;
    let file = String::from_utf8(out.stdout).ok()?;
    std::path::Path::new(&file).exists().then_some(file)
}

/// The diagram faces (regular, bold, italic, bold italic) with the files to try for each, the
/// system's answer first. The screen and the PDF export use the same files.
pub(crate) fn diagram_face_paths() -> Vec<(&'static str, Vec<String>)> {
    let lib = "/usr/share/fonts/truetype/liberation";
    // where Arial (or a metric-compatible face) lives on Linux/FreeBSD, Windows and macOS
    let win = "C:\\Windows\\Fonts";
    let mac = "/System/Library/Fonts/Supplemental";
    let faces = [
        ("arial", DIAGRAM_FONT, vec![format!("{lib}/LiberationSans-Regular.ttf"), "/usr/local/share/fonts/Liberation/LiberationSans-Regular.ttf".into(), format!("{win}\\arial.ttf"), format!("{mac}/Arial.ttf"), "/Library/Fonts/Arial.ttf".into()]),
        ("arial-b", "Arial:bold", vec![format!("{lib}/LiberationSans-Bold.ttf"), "/usr/local/share/fonts/Liberation/LiberationSans-Bold.ttf".into(), format!("{win}\\arialbd.ttf"), format!("{mac}/Arial Bold.ttf"), "/Library/Fonts/Arial Bold.ttf".into()]),
        ("arial-i", "Arial:italic", vec![format!("{lib}/LiberationSans-Italic.ttf"), "/usr/local/share/fonts/Liberation/LiberationSans-Italic.ttf".into(), format!("{win}\\ariali.ttf"), format!("{mac}/Arial Italic.ttf"), "/Library/Fonts/Arial Italic.ttf".into()]),
        ("arial-bi", "Arial:bold:italic", vec![format!("{lib}/LiberationSans-BoldItalic.ttf"), "/usr/local/share/fonts/Liberation/LiberationSans-BoldItalic.ttf".into(), format!("{win}\\arialbi.ttf"), format!("{mac}/Arial Bold Italic.ttf"), "/Library/Fonts/Arial Bold Italic.ttf".into()]),
    ];
    faces
        .into_iter()
        .map(|(name, pattern, known)| (name, system_font(pattern).into_iter().chain(known).collect()))
        .collect()
}

pub(crate) fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let faces = diagram_face_paths();
    let fallback: Vec<String> = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    for (name, paths) in faces {
        let refs: Vec<&str> = paths.iter().map(|s| s.as_str()).collect();
        let mut chain = vec![];
        let italic = name.ends_with("-i") || name.ends_with("-bi");
        if let Some((bytes, upright)) = pick_face(&refs, italic) {
            fonts.font_data.insert(name.to_string(), Arc::new(FontData::from_owned(bytes)));
            chain.push(name.to_string());
            // no italic face anywhere: the screen slants the upright one (fonts.rs)
            fonts::set_synthetic_italic(name, upright);
        }
        chain.extend(fallback.iter().cloned());
        fonts.families.insert(FontFamily::Name(name.into()), chain);
    }
    if let Some(bytes) = first_existing(&[
        "/usr/share/fonts/opentype/source-sans-pro/SourceSansPro-Regular.otf",
        "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/local/share/fonts/noto/NotoSans-Regular.ttf",
        "C:\\Windows\\Fonts\\segoeui.ttf",
    ]) {
        fonts.font_data.insert("ui".into(), Arc::new(FontData::from_owned(bytes)));
        fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "ui".into());
    }
    // the other faces and the CJK fallbacks are added when a view needs them (fonts.rs)
    fonts::install(ctx, fonts);
}

/// The app icon shown by the window manager (packaging/icons, drawn for UMLCraft).
fn window_icon() -> Option<egui::IconData> {
    let img = image::load_from_memory(include_bytes!("../packaging/icons/umlcraft-256.png")).ok()?.to_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData { rgba: img.into_raw(), width, height })
}

/// The egui style of the current theme: dark (the original's default, staruml-dark.css) or light.
pub(crate) fn setup_style(ctx: &egui::Context) {
    use ui::*;
    ctx.set_visuals(if light_theme() { egui::Visuals::light() } else { egui::Visuals::dark() });
    ctx.global_style_mut(|s| {
        let v = &mut s.visuals;
        v.panel_fill = LAYER0();
        v.window_fill = LAYER1();
        v.extreme_bg_color = INPUT();
        v.override_text_color = Some(TEXT());
        v.selection.bg_fill = ACCENT();
        v.widgets.inactive.bg_fill = INPUT();
        v.widgets.inactive.weak_bg_fill = INPUT();
        v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, INPUT_BORDER());
        v.widgets.hovered.weak_bg_fill = HOVER_ROW();
        v.widgets.active.weak_bg_fill = ACCENT();
        s.text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(13.0));
        s.text_styles.insert(egui::TextStyle::Button, egui::FontId::proportional(13.0));
        s.spacing.button_padding = egui::vec2(8.0, 3.0);
    });
}

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // command-line commands (image, --help, --version) run without a window
    let headless = || {
        let ctx = egui::Context::default();
        setup_fonts(&ctx);
        let mut out = ctx.run_ui(egui::RawInput::default(), |_| {});
        out.textures_delta.clear();
        ctx
    };
    if let Some(code) = cli::run(&args, headless) {
        std::process::exit(code);
    }
    // `--resave <in.mdj> <out.mdj>`: open a model and save it again without a window
    if let Some(i) = args.iter().position(|a| a == "--resave") {
        let (Some(src), Some(dst)) = (args.get(i + 1), args.get(i + 2)) else {
            eprintln!("usage: umlcraft --resave <in.mdj> <out.mdj>");
            std::process::exit(2);
        };
        let ctx = egui::Context::default();
        setup_fonts(&ctx);
        let mut out = ctx.run_ui(egui::RawInput::default(), |_| {});
        out.textures_delta.clear();
        let mut a = app::App::new(None);
        a.open_path(PathBuf::from(src));
        if let Some((t, d)) = a.message.take() {
            eprintln!("{t} {d}");
            std::process::exit(1);
        }
        let ok = a.save_to(PathBuf::from(dst), &canvas::EguiMeasure { ctx });
        std::process::exit(if ok { 0 } else { 1 });
    }
    let mut screenshot: Option<PathBuf> = None;
    if let Some(i) = args.iter().position(|a| a == "--screenshot") {
        screenshot = Some(PathBuf::from(args.get(i + 1).cloned().unwrap_or_else(|| "screenshot.png".into())));
    }
    // the file, template, diagram and element to open (window.rs)
    let startup = window::Startup::from_args(&args);
    if let Some(p) = &screenshot {
        if p.is_relative() {
            screenshot = std::env::current_dir().ok().map(|d| d.join(p));
        }
    }

    let mut viewport = egui::ViewportBuilder::default();
    if let Some(icon) = window_icon() {
        viewport = viewport.with_icon(icon);
    }
    viewport = viewport.with_title("UMLCraft").with_app_id("umlcraft").with_inner_size([ui::WINDOW_WIDTH, ui::WINDOW_HEIGHT]);
    // the last window bounds and maximized state (windowState.main, window.js:26-94); screenshots
    // keep the default size
    if screenshot.is_none() {
        let p = prefs::Prefs::load(prefs::default_path());
        if let Some(ws) = p.get("windowState.main") {
            let f = |k: &str| ws.get(k).and_then(|v| v.as_f64()).map(|v| v as f32);
            if let (Some(w), Some(h)) = (f("width"), f("height")) {
                if w >= 200.0 && h >= 150.0 {
                    viewport = viewport.with_inner_size([w, h]);
                }
            }
            if let (Some(x), Some(y)) = (f("x"), f("y")) {
                let (x, y) = window::clamp_saved_position(x, y);
                viewport = viewport.with_position([x, y]);
            }
            if ws.get("isMaximized").and_then(|v| v.as_bool()) == Some(true) {
                viewport = viewport.with_maximized(true);
            }
        }
    }
    let viewport = window::title_bar_options(viewport);
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    // the files the Finder opens come as an Apple Event, not as arguments (macos.rs)
    macos::install();
    let result = eframe::run_native(
        "UMLCraft",
        options,
        Box::new(move |cc| {
            setup_fonts(&cc.egui_ctx);
            setup_style(&cc.egui_ctx);
            macos::set_context(&cc.egui_ctx);
            let shot = screenshot.is_some();
            let mut a = app::App::new(screenshot);
            // screenshots start from the defaults, so they do not depend on this machine's settings
            if !shot {
                a.prefs = prefs::Prefs::load(prefs::default_path());
                a.apply_prefs();
                if let Some(dir) = prefs::default_path().as_ref().and_then(|p| p.parent()) {
                    a.load_user_keymap(dir);
                    // the local HTTP API, unless settings.json turns it off (main.js:33-38)
                    let (on, port) = api::settings(dir);
                    if on {
                        a.api_rx = api::start(port, cc.egui_ctx.clone());
                    }
                }
                a.validate_in_background = Some(cc.egui_ctx.clone());
                // not in debug builds, so that development runs leave GitHub's limit alone
                a.check_updates_on_start = !cfg!(debug_assertions);
            }
            // a screenshot opens its file at once; a window shows its splash screen first
            if shot {
                a.start(startup);
            } else {
                a.shell.startup = Some(startup);
            }
            Ok(Box::new(a))
        }),
    );
    // application:reload starts the app again once its window has closed
    window::relaunch_if_requested(&args);
    result
}
