use block2::RcBlock;
use objc2::{msg_send, sel};
use objc2_app_kit::{NSMenu, NSMenuDidAddItemNotification, NSWorkspace};
use objc2_foundation::{NSNotification, NSNotificationCenter, NSObjectProtocol};
use std::ptr::NonNull;

pub fn reduce_motion() -> bool {
    NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion()
}

/// macOS 27 hides menu images unless each item asks for its own, and Tauri has no option
/// for that. Call this before building the menu.
pub fn show_menu_images() {
    let block = RcBlock::new(|notification: NonNull<NSNotification>| {
        // SAFETY: AppKit passes a live notification for the duration of the call.
        let menu = unsafe { notification.as_ref() }
            .object()
            .and_then(|object| object.downcast::<NSMenu>().ok());
        let Some(menu) = menu else { return };
        for item in menu.itemArray() {
            if item.respondsToSelector(sel!(setPreferredImageVisibility:)) {
                const VISIBLE: isize = 1;
                // SAFETY: the item responds to this NSInteger property setter.
                unsafe { msg_send![&item, setPreferredImageVisibility: VISIBLE] }
            }
        }
    });
    // SAFETY: the block captures nothing, and menus change only on the main thread.
    let observer = unsafe {
        NSNotificationCenter::defaultCenter().addObserverForName_object_queue_usingBlock(
            Some(NSMenuDidAddItemNotification),
            None,
            None,
            &block,
        )
    };
    // The menu lives as long as the app, so the observer does too.
    std::mem::forget(observer);
}
