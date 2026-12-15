// Distributed notifications contain untrusted metadata. Use them only as invalidations.
use super::Service;
use objc2::{
    rc::Retained,
    runtime::{NSObjectProtocol, ProtocolObject},
};
use objc2_foundation::{NSDistributedNotificationCenter, NSNotification, NSString};
use std::{
    ptr::NonNull,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

pub(super) struct Events {
    pub signal: Arc<AtomicBool>,
    observer: Retained<ProtocolObject<dyn NSObjectProtocol>>,
}
impl Events {
    pub fn new(service: Service) -> Self {
        let name = NSString::from_str(match service {
            Service::Spotify => "com.spotify.client.PlaybackStateChanged",
            Service::Apple => "com.apple.Music.playerInfo",
        });
        let signal = Arc::new(AtomicBool::new(false));
        let wake = signal.clone();
        let callback = block2::RcBlock::new(move |_: NonNull<NSNotification>| {
            wake.store(true, Ordering::Release)
        });
        // SAFETY: The callback captures only a thread-safe flag and never touches GPUI.
        let observer = unsafe {
            NSDistributedNotificationCenter::defaultCenter()
                .addObserverForName_object_queue_usingBlock(Some(&name), None, None, &callback)
        };
        Self { signal, observer }
    }
}
impl Drop for Events {
    fn drop(&mut self) {
        // SAFETY: This is the token returned by this center, retained until removal.
        unsafe {
            NSDistributedNotificationCenter::defaultCenter()
                .removeObserver((*self.observer).as_ref())
        }
    }
}
