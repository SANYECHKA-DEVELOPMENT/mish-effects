// SPDX-License-Identifier: GPL-3.0-only
//! A program that is launched by winit, as ours is, and is then asked to open files the way
//! Finder does it: with an Apple event, which it sends to itself.

#[cfg(not(target_os = "macos"))]
fn main() {
    assert!(!mish_finder::listen(|_| ()), "there is nothing to hear");
}

#[cfg(target_os = "macos")]
fn main() {
    mac::a_program_that_launches_hears_what_it_is_asked_to_open();
    println!("test a_program_that_launches_hears_what_it_is_asked_to_open ... ok");
}

#[cfg(target_os = "macos")]
mod mac {
    use objc2::msg_send;
    use objc2::rc::Retained;
    use objc2_foundation::{NSAppleEventDescriptor, NSAppleEventSendOptions, NSString, NSURL};
    use std::cell::RefCell;
    use std::path::PathBuf;
    use std::rc::Rc;
    use winit::application::ApplicationHandler;
    use winit::event::WindowEvent;
    use winit::event_loop::{ActiveEventLoop, EventLoop};
    use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS};
    use winit::window::WindowId;

    fn file(path: &str) -> Retained<NSAppleEventDescriptor> {
        let url = NSURL::fileURLWithPath(&NSString::from_str(path));
        NSAppleEventDescriptor::descriptorWithFileURL(&url)
    }

    /// "Open these", to this very program.
    fn ask(about: &NSAppleEventDescriptor) {
        let me = NSAppleEventDescriptor::currentProcessDescriptor();
        let four = |s: &[u8; 4]| u32::from_be_bytes(*s);
        // SAFETY: the numbers are of the types that are asked for (the last two are 16 and 32
        // bits, -1 and 0 say "any" and "none"), and an event always comes back.
        let event: Retained<NSAppleEventDescriptor> = unsafe {
            msg_send![
                objc2::class!(NSAppleEventDescriptor),
                appleEventWithEventClass: four(b"aevt"),
                eventID: four(b"odoc"),
                targetDescriptor: &*me,
                returnID: -1_i16,
                transactionID: 0_i32,
            ]
        };
        // SAFETY: the same.
        unsafe {
            let () = msg_send![&*event, setParamDescriptor: about, forKeyword: four(b"----")];
        }
        let sent =
            event.sendEventWithOptions_timeout_error(NSAppleEventSendOptions::WaitForReply, 10.0);
        sent.expect("the event arrives");
    }

    type Files = Rc<RefCell<Vec<PathBuf>>>;

    /// Asks once it has launched, which is when a window would be made.
    struct Program {
        heard: Files,
        asked: bool,
    }

    impl ApplicationHandler for Program {
        fn resumed(&mut self, events: &ActiveEventLoop) {
            let heard = |about: &NSAppleEventDescriptor| {
                ask(about);
                self.heard.take()
            };
            let one = heard(&file("/tmp/a film.mish"));
            assert_eq!(one, [PathBuf::from("/tmp/a film.mish")]);

            let both = NSAppleEventDescriptor::listDescriptor();
            both.insertDescriptor_atIndex(&file("/tmp/Фильм.mish"), 1);
            both.insertDescriptor_atIndex(&file("/tmp/b.mish"), 2);
            let want = ["/tmp/Фильм.mish", "/tmp/b.mish"].map(PathBuf::from);
            assert_eq!(heard(&both), want);

            // Something that is no file at all.
            let none = heard(&NSAppleEventDescriptor::listDescriptor());
            assert!(none.is_empty(), "{none:?}");
            self.asked = true;
            events.exit();
        }

        fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, _: WindowEvent) {}
    }

    pub fn a_program_that_launches_hears_what_it_is_asked_to_open() {
        // NOTE: where nobody is logged in, as in a sandbox, an application never launches.
        std::thread::spawn(|| {
            std::thread::sleep(std::time::Duration::from_secs(60));
            eprintln!("the application did not launch: is there a desktop?");
            std::process::exit(1);
        });
        let heard = Files::default();
        let into = heard.clone();
        assert!(mish_finder::listen(move |p| into.borrow_mut().push(p)));

        let mut events = EventLoop::builder();
        // Without an icon in the Dock.
        events.with_activation_policy(ActivationPolicy::Prohibited);
        let events = events.build().expect("an event loop");
        let mut program = Program {
            heard,
            asked: false,
        };
        events.run_app(&mut program).expect("it runs");
        assert!(program.asked, "it never launched");
    }
}
