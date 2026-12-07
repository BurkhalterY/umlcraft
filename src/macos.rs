//! macOS: the files the Finder asks UMLCraft to open. The Finder does not pass them on the command
//! line but sends an "open documents" Apple Event, which AppKit hands to the application delegate's
//! `application:openURLs:`. winit's delegate has no such method, so it is added to its class once
//! the application is about to finish launching: the delegate exists by then, and the event that
//! launched the app has not been handled yet. The files wait in a queue until the window takes
//! them; the first ones before the start-up file is chosen (the original queues them the same way,
//! main-process/main.js:44-66).

use std::path::PathBuf;
use std::sync::Mutex;

static OPENED: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());
static CTX: Mutex<Option<egui::Context>> = Mutex::new(None);

/// Queue files to open, and wake the window.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn push(files: Vec<PathBuf>) {
    if files.is_empty() {
        return;
    }
    OPENED.lock().unwrap_or_else(|e| e.into_inner()).extend(files);
    if let Some(ctx) = CTX.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        ctx.request_repaint();
    }
}

/// The files asked for since the last call, oldest first.
pub fn take() -> Vec<PathBuf> {
    std::mem::take(&mut *OPENED.lock().unwrap_or_else(|e| e.into_inner()))
}

/// The context to wake when a file comes in while the window waits for input.
pub fn set_context(ctx: &egui::Context) {
    *CTX.lock().unwrap_or_else(|e| e.into_inner()) = Some(ctx.clone());
}

/// Listen for the Finder's files; call once, before the event loop starts. Does nothing off macOS.
pub fn install() {
    #[cfg(target_os = "macos")]
    imp::install();
}

#[cfg(target_os = "macos")]
mod imp {
    use block2::RcBlock;
    use objc2::rc::Retained;
    use objc2::runtime::{AnyClass, AnyObject, Imp, Sel};
    use objc2::{msg_send, sel};
    use objc2_foundation::{NSArray, NSNotification, NSNotificationCenter, NSString, NSURL};
    use std::path::PathBuf;
    use std::ptr::NonNull;

    /// `- (void)application:(NSApplication *)app openURLs:(NSArray<NSURL *> *)urls`
    unsafe extern "C-unwind" fn open_urls(_this: *mut AnyObject, _cmd: Sel, _app: *mut AnyObject, urls: *mut NSArray<NSURL>) {
        let Some(urls) = (unsafe { urls.as_ref() }) else { return };
        let mut files = vec![];
        for i in 0..urls.count() {
            let url = urls.objectAtIndex(i);
            if let Some(p) = url.path() {
                files.push(PathBuf::from(p.to_string()));
            }
        }
        super::push(files);
    }

    pub fn install() {
        let block = RcBlock::new(|n: NonNull<NSNotification>| {
            // the notification's object is the application
            let Some(app) = (unsafe { n.as_ref() }).object() else { return };
            let delegate: Option<Retained<AnyObject>> = unsafe { msg_send![&*app, delegate] };
            let Some(delegate) = delegate else { return };
            let cls: &AnyClass = delegate.class();
            let f: unsafe extern "C-unwind" fn(*mut AnyObject, Sel, *mut AnyObject, *mut NSArray<NSURL>) = open_urls;
            // SAFETY: the method's types are given by the encoding (void; self, _cmd, two objects)
            let imp: Imp = unsafe { std::mem::transmute::<_, Imp>(f) };
            unsafe {
                objc2::ffi::class_addMethod(cls as *const AnyClass as *mut AnyClass, sel!(application:openURLs:), imp, c"v@:@@".as_ptr());
            }
        });
        let name = NSString::from_str("NSApplicationWillFinishLaunchingNotification");
        let center = NSNotificationCenter::defaultCenter();
        let observer = unsafe { center.addObserverForName_object_queue_usingBlock(Some(&name), None, None, &block) };
        // the observer stays for the life of the app
        std::mem::forget(observer);
    }
}
