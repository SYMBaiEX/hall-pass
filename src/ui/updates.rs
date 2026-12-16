//! Sparkle lives only inside the distribution bundle. Keep all Objective-C
//! calls on GPUI's main thread and retain the controller for the app lifetime.
use super::{OpenSettings, Quit};
use gpui::{App, Global, Menu, MenuItem, actions};
use objc2::{
    msg_send,
    rc::Retained,
    runtime::{AnyClass, AnyObject},
};
use objc2_foundation::{NSBundle, NSProcessInfo, NSString};

actions!(hall, [CheckForUpdates]);

pub(super) struct Updates {
    _framework: Retained<NSBundle>,
    _controller: Retained<AnyObject>,
    updater: Retained<AnyObject>,
}
impl Global for Updates {}

impl Updates {
    fn load() -> Option<Self> {
        if hall_pass::registry::offline()
            || NSProcessInfo::processInfo()
                .operatingSystemVersion()
                .majorVersion
                < 12
        {
            return None;
        }
        let root = NSBundle::mainBundle().privateFrameworksPath()?;
        let path = NSString::from_str(&format!("{root}/Sparkle.framework"));
        let framework = NSBundle::bundleWithPath(&path)?;
        // SAFETY: Load the pinned, signed framework only from this bundle.
        // These selectors and return types match SPUStandardUpdaterController.h.
        unsafe {
            if !framework.load() {
                eprintln!("Could not load the bundled Sparkle framework");
                return None;
            }
            let class = AnyClass::get(c"SPUStandardUpdaterController")?;
            let nil = None::<&AnyObject>;
            let controller: Retained<AnyObject> = msg_send![msg_send![class, alloc],
                initWithUpdaterDelegate: nil, userDriverDelegate: nil];
            let updater = msg_send![&*controller, updater];
            Some(Self {
                _framework: framework,
                _controller: controller,
                updater,
            })
        }
    }

    pub(super) fn check(&self) {
        // SAFETY: SPUUpdater.h declares canCheckForUpdates as BOOL and checkForUpdates as void.
        unsafe {
            let ready: bool = msg_send![&*self.updater, canCheckForUpdates];
            if ready {
                let _: () = msg_send![&*self.updater, checkForUpdates];
            }
        }
    }

    pub(super) fn preferences(&self) -> (bool, bool) {
        // SAFETY: Both SPUUpdater properties are BOOLs stored by Sparkle.
        unsafe {
            (
                msg_send![&*self.updater, automaticallyChecksForUpdates],
                msg_send![&*self.updater, automaticallyDownloadsUpdates],
            )
        }
    }

    pub(super) fn set_checks(&self, enabled: bool) {
        // SAFETY: BOOL setter on the main thread.
        unsafe { msg_send![&*self.updater, setAutomaticallyChecksForUpdates: enabled] }
    }

    pub(super) fn set_downloads(&self, enabled: bool) {
        // SAFETY: BOOL setter on the main thread.
        unsafe { msg_send![&*self.updater, setAutomaticallyDownloadsUpdates: enabled] }
    }
}

pub(super) fn start(cx: &mut App) {
    if let Some(updates) = Updates::load() {
        cx.set_global(updates);
        cx.on_action(|_: &CheckForUpdates, cx| cx.global::<Updates>().check());
        cx.set_menus([Menu::new("Hall Pass").items([
            MenuItem::action("Check for Updates…", CheckForUpdates),
            MenuItem::action("Settings…", OpenSettings),
            MenuItem::Separator,
            MenuItem::action("Quit Hall Pass", Quit),
        ])]);
    }
}
