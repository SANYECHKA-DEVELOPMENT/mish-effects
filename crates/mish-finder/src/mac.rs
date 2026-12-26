// SPDX-License-Identifier: GPL-3.0-only
//! The event is taken from the system directly. AppKit would pass it to the delegate of the
//! application, but that is winit's, which has no words for files and ends the program if
//! there is another one in its place.

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::NSApplicationWillFinishLaunchingNotification;
use objc2_foundation::{
    NSAppleEventDescriptor, NSAppleEventManager, NSNotification, NSNotificationCenter, NSObject,
};
use std::path::PathBuf;

type Heard = Box<dyn Fn(PathBuf)>;

/// `kCoreEventClass`, `kAEOpenDocuments` and `keyDirectObject` of Apple's headers: numbers
/// that are written as four letters.
const CORE: u32 = u32::from_be_bytes(*b"aevt");
const OPEN: u32 = u32::from_be_bytes(*b"odoc");
const DIRECT: u32 = u32::from_be_bytes(*b"----");

define_class!(
    // SAFETY: NSObject asks nothing of those that are made from it, and this has no `Drop`.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "MishFinderListener"]
    #[ivars = Heard]
    struct Listener;

    #[allow(unsafe_code)]
    impl Listener {
        // SAFETY: a notification is what the center gives to a method with one argument.
        #[unsafe(method(launching:))]
        fn launching(&self, _: &NSNotification) {
            self.take_events();
        }

        // SAFETY: an event and the answer to it are what the manager gives to its handlers.
        #[unsafe(method(open:answer:))]
        fn open(&self, event: &NSAppleEventDescriptor, _: &NSAppleEventDescriptor) {
            for file in files(event) {
                (self.ivars())(file);
            }
        }
    }
);

impl Listener {
    fn new(heard: Heard, main: MainThreadMarker) -> Retained<Listener> {
        let this = Listener::alloc(main).set_ivars(heard);
        // SAFETY: `init` of NSObject takes nothing and gives the object back.
        #[allow(unsafe_code)]
        unsafe {
            msg_send![super(this), init]
        }
    }

    fn take_events(&self) {
        let manager = NSAppleEventManager::sharedAppleEventManager();
        let this: &AnyObject = self;
        // SAFETY: the method has the two arguments that a handler is called with, and the
        // numbers are of the type that is asked for. The manager does not keep the listener
        // alive: `listen` never lets go of it.
        #[allow(unsafe_code)]
        unsafe {
            let () = msg_send![
                &*manager,
                setEventHandler: this,
                andSelector: sel!(open:answer:),
                forEventClass: CORE,
                andEventID: OPEN,
            ];
        }
    }
}

/// The files that an event is about.
fn files(event: &NSAppleEventDescriptor) -> Vec<PathBuf> {
    // SAFETY: the number is of the type that is asked for, and nothing may come back.
    #[allow(unsafe_code)]
    let about: Option<Retained<NSAppleEventDescriptor>> =
        unsafe { msg_send![event, paramDescriptorForKeyword: DIRECT] };
    let Some(about) = about else {
        return Vec::new();
    };
    // One that is no list has no items. They are counted from 1.
    let all = match about.numberOfItems() {
        0 => vec![about],
        n => (1..=n).filter_map(|i| about.descriptorAtIndex(i)).collect(),
    };
    let path = |d: &NSAppleEventDescriptor| d.fileURLValue()?.path();
    let paths = all.iter().filter_map(|d| path(d));
    paths.map(|p| PathBuf::from(p.to_string())).collect()
}

pub fn listen(heard: Heard) -> bool {
    let Some(main) = MainThreadMarker::new() else {
        return false;
    };
    let listener = Listener::new(heard, main);
    // AppKit has a handler of its own, which it sets when it begins to launch. Ours has to come
    // after that, and before the event that the program was started with.
    let center = NSNotificationCenter::defaultCenter();
    // SAFETY: the method has the one argument that an observer is called with, and the listener
    // is an object that is there for as long as the program runs.
    #[allow(unsafe_code)]
    unsafe {
        center.addObserver_selector_name_object(
            &listener,
            sel!(launching:),
            Some(NSApplicationWillFinishLaunchingNotification),
            None,
        );
    }
    // Neither of the two keeps it.
    std::mem::forget(listener);
    true
}
