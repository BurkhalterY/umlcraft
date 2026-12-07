//! The update check: at launch (`checkUpdate.checkUpdateOnStart`) and from Help › Check for
//! Updates, a thread asks GitHub for the project's releases. A release newer than this build opens
//! the "Update available" prompt, with Download (the installer for this system, else the release
//! page), What's New and Later, as the ArtCraft apps do at start (issue #20).

use serde_json::Value;
use std::sync::mpsc::{channel, Receiver};

/// The project's releases, newest first.
pub const RELEASES_API: &str = "https://api.github.com/repos/BurkhalterY/umlcraft/releases?per_page=30";

/// A published release newer than this build.
#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    /// "0.2.3", without the tag's "v".
    pub version: String,
    /// The release page: its notes and every installer.
    pub page: String,
    /// The installer for this system, when the release has one.
    pub download: Option<String>,
}

/// The outcome of a check: the newest release when it is newer than this build.
pub type Outcome = Result<Option<Release>, String>;

/// "v1.2.3" or "1.2.3" as numbers; anything else (a pre-release suffix, a missing part) is none.
pub fn version(s: &str) -> Option<(u64, u64, u64)> {
    let s = s.trim().trim_start_matches('v');
    let mut it = s.split('.').map(|p| p.parse::<u64>().ok());
    let v = (it.next()??, it.next()??, it.next()??);
    if it.next().is_some() {
        return None;
    }
    Some(v)
}

/// The installer of a release for an `os` and `arch` (as `std::env::consts` names them), among the
/// release's asset names and links. Linux installs come from many places (a package, an AppImage,
/// an archive), so it gets the release page instead.
pub fn installer(assets: &[(String, String)], os: &str, arch: &str) -> Option<String> {
    let pick = |want: &dyn Fn(&str) -> bool| assets.iter().find(|(n, _)| want(&n.to_lowercase())).map(|(_, u)| u.clone());
    match os {
        "windows" => {
            let a = if arch == "aarch64" { "arm64" } else { "x64" };
            pick(&|n: &str| n.ends_with(&format!("-windows-{a}.msi")))
        }
        "macos" => pick(&|n: &str| n.ends_with("-macos-universal.dmg")),
        _ => None,
    }
}

/// The newest release of the GitHub answer `json` that is newer than `running`; drafts and
/// pre-releases are left out.
pub fn newest(json: &Value, running: &str) -> Option<Release> {
    let now = version(running)?;
    let mut best: Option<((u64, u64, u64), &Value)> = None;
    for r in json.as_array()? {
        if r["draft"].as_bool() == Some(true) || r["prerelease"].as_bool() == Some(true) {
            continue;
        }
        let Some(v) = r["tag_name"].as_str().and_then(version) else { continue };
        if v > now && best.is_none_or(|(b, _)| v > b) {
            best = Some((v, r));
        }
    }
    let (v, r) = best?;
    let assets: Vec<(String, String)> = r["assets"]
        .as_array()
        .map(|a| a.iter().filter_map(|a| Some((a["name"].as_str()?.to_string(), a["browser_download_url"].as_str()?.to_string()))).collect())
        .unwrap_or_default();
    let page = r["html_url"].as_str().map(str::to_string).unwrap_or_else(|| crate::ui::RELEASES_URL.to_string());
    Some(Release {
        version: format!("{}.{}.{}", v.0, v.1, v.2),
        page,
        download: installer(&assets, std::env::consts::OS, std::env::consts::ARCH),
    })
}

/// Ask GitHub on a thread of its own; the window is repainted when the answer is in.
pub fn spawn(ctx: egui::Context) -> Receiver<Outcome> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let _ = tx.send(fetch());
        ctx.request_repaint();
    });
    rx
}

fn fetch() -> Outcome {
    let builder = ureq::AgentBuilder::new().timeout(std::time::Duration::from_secs(15)).try_proxy_from_env(true);
    #[cfg(windows)]
    let builder = builder.tls_connector(std::sync::Arc::new(native_tls::TlsConnector::new().map_err(|e| e.to_string())?));
    let agent = builder.build();
    let resp = agent
        .get(RELEASES_API)
        .set("Accept", "application/vnd.github+json")
        .set("User-Agent", concat!("UMLCraft/", env!("CARGO_PKG_VERSION")))
        .call()
        .map_err(|e| match e {
            ureq::Error::Status(403 | 429, _) => "GitHub refused too many checks; try again later.".to_string(),
            e => e.to_string(),
        })?;
    let json: Value = serde_json::from_reader(resp.into_reader()).map_err(|e| e.to_string())?;
    Ok(newest(&json, env!("CARGO_PKG_VERSION")))
}

impl crate::app::App {
    /// Start a check, unless one is running. `manual` (Help › Check for Updates) also reports that
    /// this build is the newest, and a failed check.
    pub fn check_for_updates(&mut self, ctx: &egui::Context, manual: bool) {
        match &mut self.update_rx {
            Some((_, m)) => *m |= manual,
            None => self.update_rx = Some((spawn(ctx.clone()), manual)),
        }
    }

    /// The answer of a check: a newer release opens the prompt; with `manual`, the newest version
    /// and a failure are reported in a message box.
    pub fn take_update(&mut self, outcome: Outcome, manual: bool) {
        match outcome {
            Ok(Some(r)) => self.update_offer = Some(r),
            Ok(None) if manual => self.boxes.push((crate::dialogs::BoxKind::Info, concat!("UMLCraft ", env!("CARGO_PKG_VERSION"), " is the newest version.").to_string())),
            Err(e) if manual => self.message = Some(("The update check failed.".into(), e)),
            _ => {}
        }
    }

    /// The answer of the running check, then the "Update available" prompt.
    pub(crate) fn update_ui(&mut self, ctx: &egui::Context) {
        if let Some((rx, manual)) = &self.update_rx {
            let manual = *manual;
            match rx.try_recv() {
                Ok(o) => {
                    self.update_rx = None;
                    self.take_update(o, manual);
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => self.update_rx = None,
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
        let Some(r) = self.update_offer.clone() else { return };
        let icon = crate::ui::app_icon(ctx);
        crate::dialogs::dialog(ctx, "update", "Update available", |ui| {
            ui.set_max_width(420.0);
            ui.horizontal(|ui| {
                if let Some(t) = &icon {
                    ui.add(egui::Image::new((t.id(), egui::Vec2::splat(48.0))));
                }
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("UMLCraft").size(18.0).strong());
                    ui.label(format!("v{} → v{}", env!("CARGO_PKG_VERSION"), r.version));
                });
            });
            ui.add_space(6.0);
            ui.label(format!("UMLCraft {} is available with the latest features and bug fixes.", r.version));
            ui.hyperlink_to("What's New", &r.page);
            ui.add_space(6.0);
            // Download is the default (Enter), Later closes the prompt for this run (Esc)
            ui.horizontal(|ui| {
                let download = ui.button("Download");
                crate::ui::focus_primary(ui, &download);
                let later = ui.button("Later");
                if download.clicked() || ui.input(|i| i.key_pressed(egui::Key::Enter)) && !later.has_focus() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(r.download.as_deref().unwrap_or(&r.page)));
                    self.update_offer = None;
                } else if later.clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    self.update_offer = None;
                }
            });
        });
    }
}
