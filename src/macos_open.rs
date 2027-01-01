//! macOS "Open With" / double-click handling.
//!
//! Finder does not pass opened files as command-line arguments; it sends a
//! `kAEOpenDocuments` Apple Event, which eframe/winit ignores. We register an
//! `NSAppleEventManager` handler that queues the received paths; `App::ui`
//! drains the queue each frame into the batch queue, exactly like dropped
//! files. The handler also requests a repaint so opening a file while
//! Nuflow is idle in
//! the background still loads it. The bundle must additionally declare the
//! EPUB document type in `Info.plist` (see `scripts/build-universal.sh`),
//! otherwise LaunchServices refuses the open before any event is sent.

use eframe::egui;
use objc2::{
    define_class, ffi, msg_send,
    rc::Retained,
    runtime::{AnyClass, AnyObject, Bool, Imp, Sel},
    sel, AnyThread,
};
use objc2_foundation::{
    NSAppleEventDescriptor, NSAppleEventManager, NSNotification, NSNotificationCenter, NSObject,
    NSString,
};
use std::{
    path::PathBuf,
    sync::{Mutex, OnceLock},
};

// FourCC codes from AEDataModel.h / AEEvents.h.
const K_CORE_EVENT_CLASS: u32 = 0x6165_7674; // 'aevt'
const K_AE_OPEN_DOCUMENTS: u32 = 0x6f64_6f63; // 'odoc'
const KEY_DIRECT_OBJECT: u32 = 0x2d2d_2d2d; // '----'

static PENDING: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());
static REPAINT_CTX: Mutex<Option<egui::Context>> = Mutex::new(None);

/// Paths received from Finder since the last call.
pub fn take_pending() -> Vec<PathBuf> {
    PENDING
        .lock()
        .map(|mut queue| std::mem::take(&mut *queue))
        .unwrap_or_default()
}

/// Remember the egui context so the Apple Event handler can wake the UI.
pub fn set_repaint_ctx(ctx: egui::Context) {
    if let Ok(mut slot) = REPAINT_CTX.lock() {
        *slot = Some(ctx);
    }
}

fn queue_path(path: PathBuf) {
    let queued = if let Ok(mut queue) = PENDING.lock() {
        if queue.len() < MAX_OPEN_FILES_PER_EVENT {
            queue.push(path);
            true
        } else {
            false
        }
    } else {
        false
    };
    if queued {
        let ctx = REPAINT_CTX.lock().ok().and_then(|slot| slot.clone());
        if let Some(ctx) = ctx {
            ctx.request_repaint();
        }
    }
}

fn descriptor_path(descriptor: &NSAppleEventDescriptor) -> Option<PathBuf> {
    if let Some(url) = descriptor.fileURLValue() {
        if let Some(path) = url.path() {
            return Some(PathBuf::from(path.to_string()));
        }
    }
    descriptor
        .stringValue()
        .map(|value| PathBuf::from(value.to_string()))
}

const MAX_OPEN_FILES_PER_EVENT: usize = 10_000;

fn clamp_ae_item_count(count: isize) -> isize {
    count.clamp(0, MAX_OPEN_FILES_PER_EVENT as isize)
}

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "NuflowOpenDocumentsHandler"]
    struct OpenDocumentsHandler;

    impl OpenDocumentsHandler {
        #[unsafe(method(willFinishLaunching:))]
        fn will_finish_launching(&self, _notification: &NSNotification) {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                // Cold launch: AppKit decides open-documents dispatch during
                // finishLaunching, before App::new runs. Re-register the Apple
                // Event handler now and give winit's delegate the
                // application:openFiles:/openFile: methods it lacks, so the
                // queued odoc event is claimed instead of showing
                // "cannot open files in the ... format".
                install_ae_handler();
                inject_delegate_open_methods();
            }));
        }

        #[unsafe(method(handleOpenDocuments:withReplyEvent:))]
        fn handle_open_documents(
            &self,
            event: &NSAppleEventDescriptor,
            _reply: &NSAppleEventDescriptor,
        ) {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let Some(direct) = event.paramDescriptorForKeyword(KEY_DIRECT_OBJECT) else {
                    return;
                };
                let count = direct.numberOfItems();
                if count <= 0 {
                    // Single file sent as a bare descriptor instead of a list.
                    if let Some(path) = descriptor_path(&direct) {
                        if !path.as_os_str().is_empty() {
                            queue_path(path);
                        }
                    }
                    return;
                }
                // Apple Event lists are 1-based.
                for index in 1..=clamp_ae_item_count(count) {
                    if let Some(item) = direct.descriptorAtIndex(index) {
                        if let Some(path) = descriptor_path(&item) {
                            if !path.as_os_str().is_empty() {
                                queue_path(path);
                            }
                        }
                    }
                }
            }));
        }
    }
);

fn handler() -> Option<&'static Retained<OpenDocumentsHandler>> {
    static HANDLER: OnceLock<Option<Retained<OpenDocumentsHandler>>> = OnceLock::new();
    HANDLER
        .get_or_init(|| unsafe { msg_send![OpenDocumentsHandler::alloc(), init] })
        .as_ref()
}

fn install_ae_handler() {
    let Some(h) = handler() else {
        eprintln!("macOS open handler: failed to allocate OpenDocumentsHandler");
        return;
    };
    // SAFETY: the handler object lives for the whole process (OnceLock) and
    // implements `handleOpenDocuments:withReplyEvent:` with the signature
    // NSAppleEventManager expects.
    unsafe {
        NSAppleEventManager::sharedAppleEventManager()
            .setEventHandler_andSelector_forEventClass_andEventID(
                h,
                sel!(handleOpenDocuments:withReplyEvent:),
                K_CORE_EVENT_CLASS,
                K_AE_OPEN_DOCUMENTS,
            );
    }
}

fn extract_and_queue_open_files(filenames: *const AnyObject) {
    if filenames.is_null() {
        return;
    }
    let (Some(array_cls), Some(string_cls)) =
        (AnyClass::get(c"NSArray"), AnyClass::get(c"NSString"))
    else {
        return;
    };
    // SAFETY: `filenames` is checked non-null and verified to be an NSArray
    // before reading `count` or indexing elements; each element is verified
    // non-null and `NSString` before casting to `&NSString`.
    unsafe {
        let is_array: Bool = msg_send![filenames, isKindOfClass: array_cls];
        if !is_array.as_bool() {
            return;
        }
        let count: usize = msg_send![filenames, count];
        let bounded = count.min(MAX_OPEN_FILES_PER_EVENT);
        for index in 0..bounded {
            let item: *const AnyObject = msg_send![filenames, objectAtIndex: index];
            if item.is_null() {
                continue;
            }
            let is_str: Bool = msg_send![item, isKindOfClass: string_cls];
            if !is_str.as_bool() {
                continue;
            }
            let s = (&*item.cast::<NSString>()).to_string();
            if !s.is_empty() {
                queue_path(PathBuf::from(s));
            }
        }
    }
}

fn extract_and_queue_open_file(filename: *const AnyObject) -> Bool {
    if filename.is_null() {
        return Bool::NO;
    }
    let Some(string_cls) = AnyClass::get(c"NSString") else {
        return Bool::NO;
    };
    // SAFETY: `filename` is checked non-null and verified to be an NSString
    // before casting to `&NSString`.
    unsafe {
        let is_str: Bool = msg_send![filename, isKindOfClass: string_cls];
        if !is_str.as_bool() {
            return Bool::NO;
        }
        let s = (&*filename.cast::<NSString>()).to_string();
        if s.is_empty() {
            return Bool::NO;
        }
        queue_path(PathBuf::from(s));
        Bool::YES
    }
}

/// `application:openFiles:` injected into winit's delegate class.
extern "C" fn delegate_open_files(
    _this: *const AnyObject,
    _sel: Sel,
    app: *const AnyObject,
    filenames: *const AnyObject,
) {
    let handled = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        extract_and_queue_open_files(filenames);
    }))
    .is_ok();
    if !app.is_null() {
        // NSApplicationDelegateReplySuccess = 0, NSApplicationDelegateReplyFailure = 2.
        let reply: usize = if handled { 0 } else { 2 };
        // SAFETY: `app` is checked non-null and verified with `respondsToSelector:`
        // before sending `replyToOpenOrPrint:`.
        unsafe {
            let responds: Bool = msg_send![app, respondsToSelector: sel!(replyToOpenOrPrint:)];
            if responds.as_bool() {
                let _: () = msg_send![app, replyToOpenOrPrint: reply];
            }
        }
    }
}

/// `application:openFile:` injected into winit's delegate class.
extern "C" fn delegate_open_file(
    _this: *const AnyObject,
    _sel: Sel,
    _app: *const AnyObject,
    filename: *const AnyObject,
) -> Bool {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        extract_and_queue_open_file(filename)
    }))
    .unwrap_or(Bool::NO)
}

fn inject_delegate_open_methods() {
    let class = AnyClass::get(c"WinitApplicationDelegate").or_else(|| {
        let app_cls = AnyClass::get(c"NSApplication")?;
        unsafe {
            let app: *const AnyObject = msg_send![app_cls, sharedApplication];
            if app.is_null() {
                return None;
            }
            let del: *const AnyObject = msg_send![app, delegate];
            if del.is_null() {
                return None;
            }
            let del_cls: *const AnyClass = msg_send![del, class];
            if del_cls.is_null() {
                None
            } else {
                Some(&*del_cls)
            }
        }
    });
    let Some(class) = class else {
        return;
    };
    // SAFETY: signatures match NSApplicationDelegate's optional
    // application:openFiles: (v@:@@) and application:openFile: (B@:@@);
    // class_addMethod is a no-op if the method already exists.
    unsafe {
        let added_files = ffi::class_addMethod(
            class as *const AnyClass as *mut AnyClass,
            sel!(application:openFiles:),
            std::mem::transmute::<
                extern "C" fn(*const AnyObject, Sel, *const AnyObject, *const AnyObject),
                Imp,
            >(delegate_open_files),
            c"v@:@@".as_ptr(),
        );
        if !added_files.as_bool() {
            eprintln!("macOS open handler: application:openFiles: was not added (already present or rejected)");
        }
        let added_file = ffi::class_addMethod(
            class as *const AnyClass as *mut AnyClass,
            sel!(application:openFile:),
            std::mem::transmute::<
                extern "C" fn(*const AnyObject, Sel, *const AnyObject, *const AnyObject) -> Bool,
                Imp,
            >(delegate_open_file),
            c"B@:@@".as_ptr(),
        );
        if !added_file.as_bool() {
            eprintln!("macOS open handler: application:openFile: was not added (already present or rejected)");
        }
    }
}

/// Register the `kAEOpenDocuments` handler. Called early (before
/// `run_native`, so the WillFinishLaunching observer is in place for cold
/// launch) and again from `App::new` (AppKit overwrites the registration
/// during launch; re-registering after launch covers warm opens).
pub fn install() {
    install_ae_handler();
    let Some(h) = handler() else {
        return;
    };
    static OBSERVER: OnceLock<()> = OnceLock::new();
    OBSERVER.get_or_init(|| {
        // SAFETY: handler lives for the whole process and implements
        // `willFinishLaunching:`.
        unsafe {
            NSNotificationCenter::defaultCenter().addObserver_selector_name_object(
                h,
                sel!(willFinishLaunching:),
                Some(&NSString::from_str(
                    "NSApplicationWillFinishLaunchingNotification",
                )),
                None,
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    static TEST_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn clamp_ae_item_count_bounds_negative_and_excessive_values() {
        assert_eq!(clamp_ae_item_count(-5), 0);
        assert_eq!(clamp_ae_item_count(0), 0);
        assert_eq!(clamp_ae_item_count(3), 3);
        assert_eq!(
            clamp_ae_item_count((MAX_OPEN_FILES_PER_EVENT as isize) + 500),
            MAX_OPEN_FILES_PER_EVENT as isize
        );
    }

    #[test]
    fn queue_path_and_take_pending_drain_non_empty_paths() {
        let _guard = TEST_LOCK.lock().unwrap();
        let _ = take_pending();
        queue_path(PathBuf::from("/tmp/book1.epub"));
        queue_path(PathBuf::from("/tmp/book2.epub"));
        assert_eq!(
            take_pending(),
            vec![
                PathBuf::from("/tmp/book1.epub"),
                PathBuf::from("/tmp/book2.epub")
            ]
        );
        assert!(take_pending().is_empty());
    }

    #[test]
    fn queue_path_enforces_max_open_files_cap() {
        let _guard = TEST_LOCK.lock().unwrap();
        let _ = take_pending();
        for idx in 0..(MAX_OPEN_FILES_PER_EVENT + 25) {
            queue_path(PathBuf::from(format!("/tmp/book_{idx}.epub")));
        }
        let drained = take_pending();
        assert_eq!(drained.len(), MAX_OPEN_FILES_PER_EVENT);
        assert!(take_pending().is_empty());
    }
}
