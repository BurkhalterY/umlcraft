//! The update check: at launch (`checkUpdate.checkUpdateOnStart`) and from Help › Check for
//! Updates, a thread asks GitHub for the project's releases. A release newer than this build opens
//! the "Update available" prompt, with Download (the installer for this system, else the release
//! page), What's New and Later, as the ArtCraft apps do at start (issue #20). A launch asks at
//! most once a day and reuses the last answer otherwise (see [`Cache`]).

use serde_json::Value;
use std::path::{Path, PathBuf};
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

/// How long the answer of a check at launch is reused: GitHub lets one address make 60
/// unauthenticated API requests an hour, shared by every program behind it, so a launch asks at
/// most once a day. Help › Check for Updates always asks.
pub const LAUNCH_INTERVAL: u64 = 24 * 60 * 60;

/// The last check, kept between runs in `update-check.json` next to the preferences: when it was
/// made (seconds since 1970, failed ones too), and GitHub's last answer with its ETag, so that a
/// release list that has not changed comes back as a "304 Not Modified", which GitHub does not
/// count against the limit.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cache {
    pub checked: u64,
    pub etag: Option<String>,
    pub body: Option<String>,
}

impl Cache {
    pub fn default_path() -> Option<PathBuf> {
        crate::prefs::default_path().map(|p| p.with_file_name("update-check.json"))
    }

    /// The file's cache; a missing or broken file is an empty one.
    pub fn load(path: &Path) -> Cache {
        let v: Value = std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
        let s = |k: &str| v[k].as_str().map(str::to_string);
        Cache { checked: v["checked"].as_u64().unwrap_or(0), etag: s("etag"), body: s("body") }
    }

    /// Write the file through a temporary one, so that another instance never reads half of it.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let v = serde_json::json!({ "checked": self.checked, "etag": self.etag, "body": self.body });
        let tmp = path.with_extension(format!("json.{}.tmp", std::process::id()));
        std::fs::write(&tmp, v.to_string())?;
        std::fs::rename(&tmp, path)
    }
}

/// GitHub's answer to one request: the release list and its ETag, or `None` for "304 Not
/// Modified" (the list of the ETag sent).
pub type Answer = Result<Option<(Option<String>, String)>, String>;

/// One check at `now`. At launch (not `manual`), a check made less than [`LAUNCH_INTERVAL`] ago
/// is not repeated: its answer is read again from the cache. Otherwise `ask` is called with the
/// cached ETag, and the cache takes the time and the new answer.
pub fn check(cache: &mut Cache, now: u64, manual: bool, ask: impl FnOnce(Option<&str>) -> Answer) -> Outcome {
    let recent = cache.checked <= now && now - cache.checked < LAUNCH_INTERVAL;
    if !manual && recent {
        return Ok(cache.body.as_deref().and_then(|b| serde_json::from_str(b).ok()).and_then(|j| newest(&j, env!("CARGO_PKG_VERSION"))));
    }
    cache.checked = now;
    match ask(cache.etag.as_deref().filter(|_| cache.body.is_some()))? {
        Some((etag, body)) => {
            cache.etag = etag;
            cache.body = Some(body);
        }
        None if cache.body.is_none() => return Err("GitHub answered \"Not Modified\" without a release list.".into()),
        None => {}
    }
    let json: Value = serde_json::from_str(cache.body.as_deref().unwrap_or_default()).map_err(|e| e.to_string())?;
    Ok(newest(&json, env!("CARGO_PKG_VERSION")))
}

/// Why GitHub refused a request, from its status, its `x-ratelimit-remaining`,
/// `x-ratelimit-reset` (seconds since 1970) and `retry-after` headers and its JSON body. A 403 is
/// only the rate limit when GitHub says so; otherwise its own message is shown.
pub fn refusal(status: u16, remaining: Option<&str>, reset: Option<&str>, retry_after: Option<&str>, body: &str, now: u64) -> String {
    let message = serde_json::from_str::<Value>(body).ok().and_then(|v| v["message"].as_str().map(str::to_string));
    let limited = status == 429
        || status == 403 && (remaining.map(str::trim) == Some("0") || retry_after.is_some() || message.as_deref().is_some_and(|m| m.to_lowercase().contains("rate limit")));
    if limited {
        let wait = retry_after
            .and_then(|r| r.trim().parse::<u64>().ok())
            .or_else(|| reset.and_then(|r| r.trim().parse::<u64>().ok()).map(|r| r.saturating_sub(now)));
        return match wait {
            Some(w) => {
                let min = w.div_ceil(60).max(1);
                format!("GitHub's limit of requests from this network is reached; try again in {min} minute{}.", if min == 1 { "" } else { "s" })
            }
            None => "GitHub's limit of requests from this network is reached; try again later.".into(),
        };
    }
    match message {
        Some(m) => format!("GitHub answered {status}: {m}"),
        None => format!("GitHub answered {status}."),
    }
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Check on a thread of its own, with the cache file; the window is repainted when the answer is in.
pub fn spawn(ctx: egui::Context, manual: bool) -> Receiver<Outcome> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let path = Cache::default_path();
        let mut cache = path.as_deref().map(Cache::load).unwrap_or_default();
        let before = cache.clone();
        let outcome = check(&mut cache, now(), manual, ask);
        if cache != before {
            if let Some(p) = &path {
                let _ = cache.save(p);
            }
        }
        let _ = tx.send(outcome);
        ctx.request_repaint();
    });
    rx
}

/// One request to GitHub, with the ETag of the last answer.
fn ask(etag: Option<&str>) -> Answer {
    let builder = ureq::AgentBuilder::new().timeout(std::time::Duration::from_secs(15)).try_proxy_from_env(true);
    #[cfg(windows)]
    let builder = builder.tls_connector(std::sync::Arc::new(native_tls::TlsConnector::new().map_err(|e| e.to_string())?));
    let agent = builder.build();
    let mut req = agent
        .get(RELEASES_API)
        .set("Accept", "application/vnd.github+json")
        .set("User-Agent", concat!("UMLCraft/", env!("CARGO_PKG_VERSION")));
    if let Some(e) = etag {
        req = req.set("If-None-Match", e);
    }
    let resp = req.call().map_err(|e| match e {
        ureq::Error::Status(code, r) => {
            let (remaining, reset, retry) = (r.header("x-ratelimit-remaining").map(str::to_string), r.header("x-ratelimit-reset").map(str::to_string), r.header("retry-after").map(str::to_string));
            let body = r.into_string().unwrap_or_default();
            refusal(code, remaining.as_deref(), reset.as_deref(), retry.as_deref(), &body, now())
        }
        e => e.to_string(),
    })?;
    if resp.status() == 304 {
        return Ok(None);
    }
    let etag = resp.header("etag").map(str::to_string);
    let body = resp.into_string().map_err(|e| e.to_string())?;
    Ok(Some((etag, body)))
}

impl crate::app::App {
    /// Start a check, unless one is running. `manual` (Help › Check for Updates) also reports that
    /// this build is the newest, and a failed check.
    pub fn check_for_updates(&mut self, ctx: &egui::Context, manual: bool) {
        match &mut self.update_rx {
            Some((_, m)) => *m |= manual,
            None => self.update_rx = Some((spawn(ctx.clone(), manual), manual)),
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
