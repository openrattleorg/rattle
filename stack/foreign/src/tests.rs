//! Tests of `foreign`. Each module is for one system, so its tests run only there: `prng` and the second `webview` on
//! Windows (once Rattle builds for it), the first `webview`, `platform`, `icloud` and `gamekit` on macOS. On any other
//! system the crate is empty.

#[cfg(target_os = "macos")]
mod webview {
    use crate::webview::offscreen::Offscreen;
    use crate::webview::{
        Act, App, Error, Follow, Happened, MAX_SIDE, Program, Request, Response, hotkey, picture, quit, run,
        wake, within,
    };

    struct Owner(#[allow(dead_code)] std::sync::Arc<()>);

    impl Program for Owner {
        fn serve(&mut self, _: u64, _: &Request<'_>) -> Response {
            Response { status: 200, content_type: String::new(), body: Vec::new() }
        }
        fn happened(&mut self, _: u64, _: Happened) {}
        fn chosen(&mut self, _: u64) {}
        fn pressed(&mut self, _: u64) {}
        fn refused(&mut self, _: u64, _: hotkey::Refusal) {}
        fn next(&mut self) -> Option<(u64, Act)> {
            None
        }
    }

    fn app() -> App<'static> {
        App { title: "t", visible: false, scheme: "app", url: "app://localhost/", follow: |_, _| Follow::Refuse }
    }

    /// The window itself needs the main thread, which the test runner keeps: `stack/ui-desktop/test.py`
    /// opens a real one.
    #[test]
    fn a_window_off_the_main_thread_is_refused_and_its_answers_are_dropped() {
        let owned = std::sync::Arc::new(());
        let kept = owned.clone();
        let result = std::thread::spawn(move || {
            quit(); // with no window, nothing
            wake(); // the same
            run(&app(), Box::new(Owner(kept)))
        });
        assert_eq!(result.join().unwrap(), Err(Error::NotMainThread));
        assert_eq!(std::sync::Arc::strong_count(&owned), 1);
    }

    /// The size is looked at first, so this needs no main thread; a size that is fine gets as far as the thread.
    #[test]
    fn a_picture_with_no_pixels_or_too_many_is_refused() {
        let take = |width, height| {
            std::thread::spawn(move || {
                let taken = picture(&app(), (width, height), Box::new(Owner(Default::default()))).map(|_| ());
                let opened = Offscreen::open(&app(), (width, height), true, Box::new(Owner(Default::default())));
                assert_eq!(opened.map(|_| ()), taken);
                taken
            }).join().unwrap()
        };
        let most = MAX_SIDE as f64;
        for (width, height) in [(0.0, 9.0), (9.0, -1.0), (f64::NAN, 9.0), (most + 0.5, 9.0), (9.0, f64::INFINITY)] {
            assert_eq!(take(width, height), Err(Error::NoPicture), "{width} by {height}");
        }
        assert_eq!(take(most, 0.5), Err(Error::NotMainThread));
    }

    #[test]
    fn a_window_has_a_finite_size_and_place() {
        let far = MAX_SIDE as f64;
        for (asked, given) in [
            ((3000.5, -40.0), (3000.5, -40.0)), ((far, -far), (far, -far)), ((far + 1.0, -far - 1.0), (far, -far)),
            ((f64::INFINITY, f64::NEG_INFINITY), (far, -far)), ((-1e300, 1e300), (-far, far)),
        ] {
            let at = within(asked);
            assert_eq!((at.x, at.y), given, "{asked:?}");
        }
        let at = within((f64::NAN, f64::NAN));
        assert!(at.x.is_finite() && at.y.is_finite());
    }

    /// Nothing checks the thread again after `open`, so the type has to stay there. This does not compile when
    /// `Offscreen` is `Send`: `_` could then be either.
    #[test]
    fn an_offscreen_page_cannot_leave_its_thread() {
        trait Sent<T> {
            fn one() {}
        }
        impl<T> Sent<()> for T {}
        impl<T: Send> Sent<u8> for T {}
        <Offscreen as Sent<_>>::one();
    }
}

#[cfg(target_os = "macos")]
mod surface;

#[cfg(target_os = "macos")]
mod platform {
    use crate::platform::{Media, ask_media, badge, declared, media_status};

    /// This test program is not in an app, so it has no `Info.plist`; `stack/ui-desktop/native.py` has one.
    #[test]
    fn without_a_reason_in_info_plist_nothing_is_asked() {
        for media in [Media::Camera, Media::Microphone] {
            assert!(!declared(media.key()));
            assert!(!ask_media(media));
            assert!(media_status(media).is_some_and(|status| (0..4).contains(&status)), "{media:?}");
        }
    }

    #[test]
    fn the_dock_icon_is_left_alone_without_a_window() {
        assert_eq!(badge("3"), None);
    }
}

/// The system's own calls on this program and on files in the temporary folder. The program names no developer, so
/// iCloud itself is closed to it.
#[cfg(target_os = "macos")]
mod icloud {
    use crate::entitlement::has;
    use crate::icloud::{Access, Person, container, coordinated, known, person, uploaded};
    use crate::platform::pooled;
    use crate::webview::string;
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::sync::mpsc::channel;
    use std::time::Duration;
    use std::{env, fs, thread};

    /// A folder for one test, by its whole name, without a link on the way.
    struct Place(PathBuf);

    impl Place {
        fn new(name: &str) -> Place {
            let path = env::temp_dir().canonicalize().unwrap().join(format!("foreign-{}-{name}", std::process::id()));
            fs::create_dir(&path).unwrap();
            Place(path)
        }
    }

    impl Drop for Place {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    // Keys that any program may have. macOS ends one whose signature has another key and no developer's leave for it.
    const YES: &str = "com.apple.security.cs.allow-jit";
    const NO: &str = "com.apple.security.cs.disable-library-validation";
    const LIST: &str = "com.apple.security.cs.allow-unsigned-executable-memory";

    #[test]
    fn a_program_has_the_entitlements_of_its_signature() {
        const AGAIN: &str = "FOREIGN_TESTS_SIGNED";
        if env::var_os(AGAIN).is_some() {
            assert_eq!([YES, NO, LIST, "com.apple.security.cs.other"].map(has), [true, false, true, false]);
            return;
        }
        assert_eq!([YES, "com.apple.developer.icloud-services"].map(has), [false, false]);

        // The same test in a copy of this program with a signature that has them.
        let place = Place::new("signed");
        let (copy, list) = (place.0.join("copy"), place.0.join("list.plist"));
        fs::copy(env::current_exe().unwrap(), &copy).unwrap();
        let text = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?><plist version=\"1.0\"><dict><key>{YES}</key><true/>\
             <key>{NO}</key><false/><key>{LIST}</key><array><string>x</string></array></dict></plist>"
        );
        fs::write(&list, text).unwrap();
        let signed = Command::new("/usr/bin/codesign").args(["--force", "--sign", "-", "--entitlements"]).arg(&list).arg(&copy).output();
        let signed = signed.unwrap();
        assert!(signed.status.success(), "{signed:?}");
        let test = "tests::icloud::a_program_has_the_entitlements_of_its_signature";
        let ran = Command::new(&copy).args(["--exact", test]).env(AGAIN, "1").output().unwrap();
        assert!(ran.status.success() && String::from_utf8_lossy(&ran.stdout).contains("1 passed"), "{ran:?}");
    }

    /// A text stands for the system's token here: an object that is the same as another with the same words.
    #[test]
    fn a_person_is_told_from_another_also_later() {
        // SAFETY: a text, which no method of `NSString` changes, or null.
        let keep = |words: &str| pooled(|| unsafe { Person::keep(string(words)) });
        let long = "a text that is too long to be kept in the pointer itself";
        let (ann, again, bob) = (keep(long), keep(long), keep("bob"));
        assert!(ann.is_some() && ann == again && ann != bob && bob != None);
        drop(again);
        assert!(thread::spawn(move || ann == keep(long) && ann != bob).join().unwrap());
        // SAFETY: null.
        assert!(unsafe { Person::keep(std::ptr::null_mut()) }.is_none());
    }

    #[test]
    fn without_an_entitlement_there_is_no_container_whoever_is_signed_in() {
        assert!(person() == person()); // somebody or nobody: it is about this Mac
        assert_eq!([None, Some("iCloud.org.openrattle.none"), Some("")].map(container), [None, None, None]);
    }

    #[test]
    fn a_file_is_read_written_and_removed_at_the_place_that_the_system_gives() {
        let place = Place::new("files");
        let file = place.0.join("a b\u{e9}.save");
        let mut calls = 0;
        coordinated(&file, Access::Write, &mut |path| {
            calls += 1;
            fs::write(path, b"one").unwrap();
        }).unwrap();
        assert_eq!((calls, fs::read(&file).unwrap()), (1, b"one".to_vec()));
        let mut found = Vec::new();
        coordinated(&file, Access::Read, &mut |path| found = fs::read(path).unwrap()).unwrap();
        assert_eq!(found, b"one");
        let mut names = 0;
        coordinated(&place.0, Access::Look, &mut |path| names = fs::read_dir(path).unwrap().count()).unwrap();
        assert_eq!(names, 1);
        assert_eq!(uploaded(&file), Ok(false)); // it isn't kept in iCloud
        let changed = fs::metadata(&file).unwrap().modified().unwrap().duration_since(std::time::UNIX_EPOCH).unwrap();
        let (size, date) = known(&file).unwrap();
        assert!(size == 3 && date.abs_diff(changed.as_millis() as u64) <= 1, "{size} {date} {changed:?}");
        assert!(known(&place.0.join("none.save")).is_err());
        coordinated(&file, Access::Delete, &mut |path| fs::remove_file(path).unwrap()).unwrap();
        assert!(!file.exists());
    }

    #[test]
    fn a_path_that_is_not_whole_is_refused() {
        for path in ["a.save", "", "/a\0b"] {
            let mut called = false;
            let refused = coordinated(Path::new(path), Access::Read, &mut |_| called = true).unwrap_err();
            assert_eq!((refused.domain.as_str(), refused.code, called), ("", 0, false), "{path:?}");
            assert_eq!(refused.text, "not a whole path in UTF-8", "{path:?}");
            assert!(uploaded(Path::new(path)).is_err() && known(Path::new(path)).is_err());
        }
    }

    #[test]
    fn a_call_inside_another_is_refused_and_the_next_one_is_not() {
        let place = Place::new("inside");
        let (file, other) = (place.0.join("a.save"), place.0.join("b.save"));
        let (mut inner, mut called) = (None, false);
        coordinated(&file, Access::Write, &mut |_| {
            inner = Some(coordinated(&other, Access::Read, &mut |_| called = true));
        }).unwrap();
        assert!(!called);
        assert_eq!(inner.unwrap().unwrap_err().text, "one file at a time");
        coordinated(&file, Access::Write, &mut |_| ()).unwrap();
    }

    #[test]
    fn a_reader_waits_until_the_writer_is_done() {
        let place = Place::new("turn");
        let file = place.0.join("a.save");
        let (read, found) = channel();
        coordinated(&file, Access::Write, &mut |path| {
            fs::write(path, b"half").unwrap();
            let (asks, asking) = channel();
            let (file, read) = (file.clone(), read.clone());
            thread::spawn(move || {
                asks.send(()).unwrap();
                coordinated(&file, Access::Read, &mut |path| read.send(fs::read(path).unwrap()).unwrap()).unwrap();
            });
            asking.recv().unwrap();
            // The reader runs, and is not done while the writer is at it.
            assert!(found.recv_timeout(Duration::from_millis(300)).is_err());
            fs::write(path, b"whole").unwrap();
        }).unwrap();
        assert_eq!(found.recv_timeout(Duration::from_secs(20)).unwrap(), b"whole");
    }
}

#[cfg(target_os = "macos")]
mod gamekit {
    //! GameKit is opened here and its classes are looked at, but none of its methods is called: that would greet the
    //! player of this Mac. Its answers are played by an object of a class of our own with the same methods.

    use crate::gamekit::{
        Ask, Board, Entry, HANDLER, Known, Person, Range, Reached, Told, achievements, asked, board, heard, known_achievements,
        local, taken, on_boards, on_done, on_entries, on_known, on_proof, on_reached, open, proof, report, serving, submit, told, Time,
    };
    use crate::icloud::Failure;
    use crate::platform::pooled;
    use crate::webview::{Id, Sel, _dispatch_main_q, class, dispatch_async_f, sel, send, send_id, string};
    use std::ffi::{CStr, c_char, c_void};
    use std::mem::transmute;
    use std::process::Command;
    use std::ptr::{null, null_mut};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Mutex, OnceLock};
    use std::time::{Duration, Instant};
    use std::{env, thread};

    #[allow(clashing_extern_declarations)]
    unsafe extern "C" {
        #[link_name = "objc_msgSend"]
        fn send_two(to: Id, sel: Sel, a: Id, b: isize, c: Id) -> Id;
        #[link_name = "objc_msgSend"]
        fn send_data(to: Id, sel: Sel, bytes: *const u8, length: usize) -> Id;
        fn objc_allocateClassPair(parent: Id, name: *const c_char, extra: usize) -> Id;
        fn objc_registerClassPair(class: Id);
        fn class_addMethod(class: Id, name: Sel, does: *const c_void, types: *const c_char) -> bool;
        fn class_getInstanceMethod(class: Id, name: Sel) -> *const c_void;
        fn class_getClassMethod(class: Id, name: Sel) -> *const c_void;
        fn class_getProperty(class: Id, name: *const c_char) -> *const c_void;
        fn property_getAttributes(property: *const c_void) -> *const c_char;
        fn method_getTypeEncoding(method: *const c_void) -> *const c_char;
        fn _Block_copy(block: *const c_void) -> *mut c_void;
        fn _Block_release(block: *const c_void);
    }

    const SOON: Duration = Duration::from_millis(50);
    const LATER: Duration = Duration::from_secs(20);

    fn failed(domain: &str, code: isize) -> Id {
        // SAFETY: a class method of this type; the text is an `NSString` and there is no dictionary.
        unsafe { send_two(class(c"NSError"), sel(c"errorWithDomain:code:userInfo:"), string(domain), code, null_mut()) }
    }

    fn list(of: Id) -> Id {
        // SAFETY: a class method that takes an object which is not null.
        unsafe { send_id(class(c"NSArray"), sel(c"arrayWithObject:"), of) }
    }

    fn data(bytes: &[u8]) -> Id {
        // SAFETY: copies `length` bytes, all inside `bytes`.
        unsafe { send_data(class(c"NSData"), sel(c"dataWithBytes:length:"), bytes.as_ptr(), bytes.len()) }
    }

    extern "C" fn itself(this: Id, _: Sel) -> Id {
        this
    }
    extern "C" fn id(_: Id, _: Sel) -> Id {
        string("T:_0a")
    }
    extern "C" fn name(_: Id, _: Sel) -> Id {
        string("Ann\u{e9}")
    }
    extern "C" fn wins(_: Id, _: Sel) -> Id {
        string("org.wins")
    }
    extern "C" fn shown(_: Id, _: Sel) -> Id {
        string("1,200 points")
    }
    extern "C" fn three(_: Id, _: Sel) -> isize {
        3
    }
    extern "C" fn score(_: Id, _: Sel) -> isize {
        -1200
    }
    extern "C" fn half(_: Id, _: Sel) -> f64 {
        50.5
    }
    extern "C" fn yes(_: Id, _: Sel) -> bool {
        true
    }
    extern "C" fn no(_: Id, _: Sel) -> bool {
        false
    }
    static ASKED: Mutex<Option<(isize, isize, Range)>> = Mutex::new(None);
    /// The board's own method: writes down the question, and answers with itself.
    unsafe extern "C" fn load(this: Id, _: Sel, players: isize, time: isize, range: Range, ask: *const Ask) {
        *ASKED.lock().unwrap() = Some((players, time, range));
        // SAFETY: the block takes these.
        unsafe { transmute::<*const c_void, OnEntries>((*ask).invoke)(ask, this, list(this), 1, null_mut()) };
    }
    type OnEntries = unsafe extern "C" fn(*const Ask, Id, Id, isize, Id);
    type OnDone = unsafe extern "C" fn(*const Ask, Id);

    /// An object with the methods of everything that GameKit answers with.
    fn stand_in() -> Id {
        static CLASS: OnceLock<usize> = OnceLock::new();
        open().unwrap();
        let class = *CLASS.get_or_init(|| {
            let methods: [(&CStr, *const c_void, &CStr); 13] = [
                (c"player", itself as *const c_void, c"@@:"),
                (c"teamPlayerID", id as *const c_void, c"@@:"),
                (c"displayName", name as *const c_void, c"@@:"),
                (c"scopedIDsArePersistent", no as *const c_void, c"B@:"),
                (c"rank", three as *const c_void, c"q@:"),
                (c"score", score as *const c_void, c"q@:"),
                (c"formattedScore", shown as *const c_void, c"@@:"),
                (c"identifier", wins as *const c_void, c"@@:"),
                (c"percentComplete", half as *const c_void, c"d@:"),
                (c"isHidden", yes as *const c_void, c"B@:"),
                (c"absoluteString", shown as *const c_void, c"@@:"),
                (c"isAuthenticated", yes as *const c_void, c"B@:"),
                (c"loadEntriesForPlayerScope:timeScope:range:completionHandler:", load as *const c_void, c"v@:qq{_NSRange=QQ}@?"),
            ];
            // SAFETY: a new class with a name of its own, made once; each function has the type that is written beside it.
            unsafe {
                let new = objc_allocateClassPair(class(c"NSObject"), c"OpenRattleGameKitStandIn".as_ptr(), 0);
                assert!(!new.is_null());
                for (name, does, types) in methods {
                    assert!(class_addMethod(new, sel(name), does, types.as_ptr()));
                }
                objc_registerClassPair(new);
                new as usize
            }
        });
        // SAFETY: a class from above; `new` and `autorelease` are those of `NSObject`.
        unsafe { send(send(class as Id, sel(c"new")), sel(c"autorelease")) }
    }

    fn person() -> Person {
        Person { id: "T:_0a".into(), name: "Ann\u{e9}".into(), lasting: false }
    }

    fn entry() -> Entry {
        Entry { person: person(), rank: 3, score: -1200, text: "1,200 points".into() }
    }

    /// The methods are called by the types that are written here, so macOS has to have them with the same ones.
    #[test]
    fn gamekit_has_each_method_with_the_type_that_it_is_called_by() {
        open().unwrap();
        let methods: [(bool, &CStr, &CStr, &str); 15] = [
            (true, c"GKLocalPlayer", c"localPlayer", "@@:"),
            (false, c"GKLocalPlayer", c"setAuthenticateHandler:", "v@:@?"),
            (false, c"GKLocalPlayer", c"isAuthenticated", "B@:"),
            (false, c"GKLocalPlayer", c"fetchItemsForIdentityVerificationSignature:", "v@:@?"),
            (false, c"GKPlayer", c"teamPlayerID", "@@:"),
            (false, c"GKPlayer", c"displayName", "@@:"),
            (false, c"GKPlayer", c"scopedIDsArePersistent", "B@:"),
            (true, c"GKLeaderboard", c"submitScore:context:player:leaderboardIDs:completionHandler:", "v@:qQ@@@?"),
            (true, c"GKLeaderboard", c"loadLeaderboardsWithIDs:completionHandler:", "v@:@@?"),
            (false, c"GKLeaderboard", c"loadEntriesForPlayerScope:timeScope:range:completionHandler:", "v@:qq{_NSRange=QQ}@?"),
            (false, c"GKLeaderboardEntry", c"player", "@@:"),
            (true, c"GKAchievement", c"loadAchievementsWithCompletionHandler:", "v@:@?"),
            (true, c"GKAchievement", c"reportAchievements:withCompletionHandler:", "v@:@@?"),
            (false, c"GKAchievement", c"initWithIdentifier:", "@@:@"),
            (true, c"GKAchievementDescription", c"loadAchievementDescriptionsWithCompletionHandler:", "v@:@?"),
        ];
        for (of_class, whose, method, types) in methods {
            // SAFETY: looks a method up without calling it; each answer is checked.
            let found = unsafe {
                let look = if of_class { class_getClassMethod } else { class_getInstanceMethod };
                let found = look(class(whose), sel(method));
                assert!(!found.is_null(), "{whose:?} {method:?}");
                CStr::from_ptr(method_getTypeEncoding(found)).to_str().unwrap()
            };
            // Without the sizes. A `BOOL` is a `char` on a Mac with an Intel processor.
            let found: String = found.chars().filter(|c| !c.is_ascii_digit()).map(|c| if c == 'c' { 'B' } else { c }).collect();
            assert_eq!(found, types, "{whose:?} {method:?}");
        }
        // These an object hands on to another one, so that the class only declares them.
        let properties = [
            (c"GKLeaderboardEntry", c"rank", "Tq,R"),
            (c"GKLeaderboardEntry", c"score", "Tq,R"),
            (c"GKLeaderboardEntry", c"formattedScore", "T@\"NSString\",R"),
            (c"GKAchievement", c"identifier", "T@\"NSString\""),
            (c"GKAchievement", c"percentComplete", "Td,D"), // not `R`: it can be set
            (c"GKAchievementDescription", c"identifier", "T@\"NSString\",R"),
            (c"GKAchievementDescription", c"hidden", "TB,R,D,GisHidden"),
        ];
        for (whose, property, types) in properties {
            // SAFETY: looks a property up; the answer is checked.
            let found = unsafe {
                let found = class_getProperty(class(whose), property.as_ptr());
                assert!(!found.is_null(), "{whose:?} {property:?}");
                CStr::from_ptr(property_getAttributes(found)).to_str().unwrap().replacen("Tc", "TB", 1)
            };
            assert!(found.starts_with(types), "{whose:?} {property:?} {found}");
        }
    }

    #[test]
    fn a_block_is_copied_and_called_as_the_system_does_it() {
        let answer = asked(LATER, |ticket| {
            let ask = Ask::new(ticket, on_done as *const c_void);
            // SAFETY: a block by the published layout; its copy is called once with what `on_done` takes.
            unsafe {
                let copy = _Block_copy((&raw const ask).cast());
                assert_ne!(copy.cast_const(), (&raw const ask).cast());
                thread::spawn({
                    let copy = copy as usize;
                    move || {
                        let copy = copy as *const Ask;
                        transmute::<*const c_void, OnDone>((*copy).invoke)(copy, null_mut());
                        _Block_release(copy.cast());
                    }
                });
            }
        });
        assert_eq!(answer, Ok(Told::Done));
        let handler = (&raw const HANDLER).cast();
        // SAFETY: a block without anything in it, which the system does not copy.
        assert_eq!(unsafe { _Block_copy(handler) }.cast_const(), handler);
    }

    #[test]
    fn an_answer_goes_to_who_asked_and_only_the_first_one_counts() {
        let mut late = 0;
        let none = asked(SOON, |ticket| late = ticket).unwrap_err();
        assert_eq!((none.domain.as_str(), none.text.as_str()), ("", "Game Center did not answer in time"));
        let answer = asked(LATER, |ticket| {
            assert_ne!(ticket, late);
            told(late, Ok(Told::Done)); // for a question that nobody waits for any more
            told(ticket, Ok(Told::NoBoard));
            told(ticket, Ok(Told::Done));
        });
        assert_eq!(answer, Ok(Told::NoBoard));
    }

    #[test]
    fn what_gamekit_answers_is_read() {
        let it = stand_in();
        let nothing = null_mut();
        let entries = |own, all| asked(LATER, |ticket| unsafe { on_entries(&Ask::new(ticket, null()), own, all, 9, nothing) });
        // SAFETY, here and below: the functions get a block with a ticket, and objects with the methods that they call.
        assert_eq!(entries(it, list(it)), Ok(Told::Board(Board { own: Some(entry()), entries: vec![entry()] })));
        assert_eq!(entries(nothing, nothing), Ok(Told::Board(Board { own: None, entries: Vec::new() })));
        let reached = asked(LATER, |ticket| unsafe { on_reached(&Ask::new(ticket, null()), list(it), nothing) });
        assert_eq!(reached, Ok(Told::Reached(vec![Reached { id: "org.wins".into(), percent: 50.5 }])));
        let known = asked(LATER, |ticket| unsafe { on_known(&Ask::new(ticket, null()), list(it), nothing) });
        assert_eq!(known, Ok(Told::Known(vec![Known { id: "org.wins".into(), hidden: true }])));
        let proof = asked(LATER, |ticket| unsafe { on_proof(&Ask::new(ticket, null()), it, data(b"sig"), data(b""), 1 << 40, nothing) });
        let Ok(Told::Proof(proof)) = proof else { panic!("{proof:?}") };
        assert_eq!((proof.url.as_str(), &*proof.signature, &*proof.salt, proof.timestamp), ("1,200 points", &b"sig"[..], &b""[..], 1 << 40));
    }

    #[test]
    fn an_error_of_gamekit_is_the_answer_whatever_comes_with_it() {
        let it = stand_in();
        type Call = fn(*const Ask, Id, Id);
        // SAFETY: as in the test above.
        let calls: [Call; 6] = [
            |ask, _, error| unsafe { on_done(ask, error) },
            |ask, it, error| unsafe { on_boards(ask, list(it), error) },
            |ask, it, error| unsafe { on_entries(ask, it, list(it), 1, error) },
            |ask, it, error| unsafe { on_reached(ask, list(it), error) },
            |ask, it, error| unsafe { on_known(ask, list(it), error) },
            |ask, _, error| unsafe { on_proof(ask, null_mut(), null_mut(), null_mut(), 0, error) },
        ];
        for call in calls {
            let failure = asked(LATER, |ticket| call(&Ask::new(ticket, null()), it, failed("GKErrorDomain", 6))).unwrap_err();
            assert_eq!((failure.domain.as_str(), failure.code), ("GKErrorDomain", 6));
        }
    }

    #[test]
    fn a_board_is_found_first_and_then_asked_for_the_entries() {
        let it = stand_in();
        let range = Range { location: 4, length: 7 };
        let boards = |found| asked(LATER, |ticket| {
            let mut ask = Ask::new(ticket, null());
            (ask.players, ask.time, ask.range) = (1, 2, range);
            unsafe { on_boards(&ask, found, null_mut()) }
        });
        assert_eq!(boards(list(it)), Ok(Told::Board(Board { own: Some(entry()), entries: vec![entry()] })));
        assert_eq!(*ASKED.lock().unwrap(), Some((1, 2, range)));
        // SAFETY: a class method without arguments.
        assert_eq!(boards(unsafe { send(class(c"NSArray"), sel(c"array")) }), Ok(Told::NoBoard));
        assert_eq!(boards(null_mut()), Ok(Told::NoBoard));
    }

    #[test]
    fn no_more_entries_are_given_than_were_asked_for() {
        let answer = || Told::Board(Board { own: Some(entry()), entries: vec![entry(), entry()] });
        for (count, given) in [(0, 0), (1, 1), (2, 2), (100, 2)] {
            let board = taken(answer(), count).unwrap().unwrap();
            assert_eq!((board.own, board.entries.len()), (Some(entry()), given));
        }
        assert_eq!(taken(Told::NoBoard, 5), Ok(None));
        assert!(taken(Told::Done, 5).is_err());
    }

    /// The handler is called by hand, since `local` would tell GameKit that a game has started.
    #[test]
    fn the_last_word_about_who_is_signed_in_counts() {
        open().unwrap();
        let late = Failure { domain: String::new(), code: 0, text: "Game Center did not answer in time".into() };
        assert_eq!(heard(SOON), Err(late));
        // SAFETY: what GameKit passes: no window, and an error or none.
        let say = |error| pooled(|| unsafe { (HANDLER.invoke)(&HANDLER, null_mut(), error) });
        thread::scope(|scope| {
            scope.spawn(|| {
                thread::sleep(SOON);
                say(failed("GKErrorDomain", 2));
            });
            let start = Instant::now();
            assert_eq!(heard(LATER).unwrap().map(|why| why.code), Some(2));
            assert!(start.elapsed() < LATER);
        });
        say(null_mut());
        assert_eq!(heard(LATER), Ok(None));
    }

    /// The test runner has the main thread to itself. So a new process does this before its `main`, with the name of
    /// the work in a variable, and ends.
    #[used]
    #[unsafe(link_section = "__DATA,__mod_init_func")]
    static BEFORE_MAIN: extern "C" fn() = {
        extern "C" fn before_main() {
            match env::var(WORK).as_deref() {
                Ok("ask") => ask_everything(),
                Ok("serve") => serve_the_system(),
                _ => return,
            }
            println!("done");
            std::process::exit(0);
        }
        before_main
    };
    const WORK: &str = "FOREIGN_TESTS_ON_MAIN";

    fn on_the_main_thread(work: &str) {
        let ran = Command::new(env::current_exe().unwrap()).env(WORK, work).output().unwrap();
        assert!(ran.status.success() && ran.stdout == b"done\n", "{ran:?}");
    }

    /// If one of these asked all the same, it would wait there for an answer that can't come.
    fn ask_everything() {
        // One after the other: when the first is not refused, none of the others is called.
        let calls: [fn() -> Option<Failure>; 8] = [
            || open().err(),
            || local(SOON).err(),
            || submit("p", "b", 1, SOON).err(),
            || board("b", false, Time::Ever, 1, 1, SOON).err(),
            || achievements(SOON).err(),
            || known_achievements(SOON).err(),
            || report("p", "a", 1.0, SOON).err(),
            || proof("nobody", SOON).err(),
        ];
        for call in calls {
            assert_eq!(call().unwrap().text, "not on the main thread, where Game Center answers");
        }
    }

    #[test]
    fn nothing_is_asked_on_the_main_thread() {
        on_the_main_thread("ask");
    }

    fn serve_the_system() {
        static SERVED: AtomicBool = AtomicBool::new(false);
        unsafe extern "C" fn serve(_: *mut c_void) {
            SERVED.store(true, Ordering::SeqCst);
        }
        let main = thread::current().id();
        let (elsewhere, served) = serving(|| {
            // SAFETY: the queue of the main thread, and a function that does not look at its argument.
            unsafe { dispatch_async_f(&raw const _dispatch_main_q, null_mut(), serve) };
            let start = Instant::now();
            while !SERVED.load(Ordering::SeqCst) && start.elapsed() < LATER {
                thread::sleep(Duration::from_millis(5));
            }
            (thread::current().id() != main, SERVED.load(Ordering::SeqCst))
        });
        assert!(elsewhere && served, "{elsewhere} {served}");
    }

    #[test]
    fn the_main_thread_serves_while_the_work_is_done() {
        on_the_main_thread("serve");
        // Any other thread does the work itself.
        let here = thread::current().id();
        assert_eq!(serving(|| thread::current().id()), here);
    }
}

/// None of these shows a notice or a question: this test program is not in an app.
#[cfg(target_os = "macos")]
mod notify {
    use crate::notify::{Question, ask, delegate, in_app, load, request, show, status};
    use crate::platform::{Block, pooled};
    use crate::webview::{Id, Sel, sel, send, text};
    use std::ffi::c_void;
    use std::ptr::null_mut;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    #[test]
    fn outside_an_app_nothing_is_asked_or_shown() {
        assert!(!in_app());
        assert_eq!(status(), None);
        assert!(!ask());
        assert!(!show("order", "Ready", "Table 4"));
    }

    /// The only test that asks a `Question`: outside an app `status` makes none.
    #[test]
    fn an_answer_that_comes_late_is_not_taken_for_a_later_one() {
        let late = Question::take();
        assert_eq!(late.wait(Duration::ZERO), None, "macOS says nothing in time");
        let next = Question::take();
        assert!(!std::ptr::eq(late, next));
        late.settle(1);
        assert_eq!(next.wait(Duration::ZERO), None, "that was the answer to the first");
        next.settle(2);
        assert_eq!(next.wait(Duration::ZERO), Some(2));
        // An answered one is asked again, and its old answer is gone.
        let again = Question::take();
        assert!(std::ptr::eq(again, next));
        assert_eq!(again.wait(Duration::ZERO), None);
    }

    #[test]
    fn a_notice_says_what_it_was_given() {
        assert!(load());
        for [name, title, body] in [["order", "Ready", "Table 4 \u{2013} \"now\""], ["", "", ""]] {
            // SAFETY: the classes are there, and each method gives an object or null.
            pooled(|| unsafe {
                let request = request(name, title, body);
                assert_eq!(text(send(request, sel(c"identifier"))), name);
                assert!(send(request, sel(c"trigger")).is_null(), "at once");
                let content = send(request, sel(c"content"));
                assert_eq!(text(send(content, sel(c"title"))), title);
                assert_eq!(text(send(content, sel(c"body"))), body);
            });
        }
    }

    static SEEN: AtomicUsize = AtomicUsize::new(0);

    unsafe extern "C" fn seen(_: *const Block, options: usize) {
        SEEN.store(options, Ordering::SeqCst);
    }

    /// Asks the delegate as macOS does.
    #[test]
    fn a_notice_shows_while_the_program_is_in_front() {
        static DONE: Block = Block::new(seen as *const c_void);
        #[allow(clashing_extern_declarations)]
        unsafe extern "C" {
            #[link_name = "objc_msgSend"]
            fn send_present(to: Id, sel: Sel, center: Id, notice: Id, done: *const Block);
        }
        assert!(load());
        let method = sel(c"userNotificationCenter:willPresentNotification:withCompletionHandler:");
        assert_eq!(delegate(), delegate(), "one for the program");
        // SAFETY: the delegate has the method, which uses only the block.
        unsafe { send_present(delegate(), method, null_mut(), null_mut(), &raw const DONE) };
        assert_eq!(SEEN.load(Ordering::SeqCst), 1 << 3 | 1 << 4, "in the list and as a banner");
    }
}

/// These need WebView2, but no screen.
#[cfg(windows)]
mod webview {
    use crate::webview::{Act, App, Error, Follow, Happened, Program, Request, Response, Window, hotkey, quit, run};
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::sync::mpsc::{Sender, channel};
    use std::sync::{Mutex, MutexGuard, PoisonError};
    use std::thread;
    use std::time::{Duration, Instant};

    /// The tests share a process, in which one program runs at a time.
    pub(super) fn turn() -> MutexGuard<'static, ()> {
        static TURN: Mutex<()> = Mutex::new(());
        TURN.lock().unwrap_or_else(PoisonError::into_inner)
    }

    const APP: App<'static> =
        App { title: "none", visible: false, scheme: "app", url: "app://localhost/", follow: |_, _| Follow::Refuse };

    /// Does what the closure says when it is asked what to do next, and sends the windows that it hears are closed.
    struct Asked<F>(F, Option<Sender<u64>>);

    impl<F: FnMut() -> Option<(u64, Act)>> Program for Asked<F> {
        fn serve(&mut self, _: u64, _: &Request<'_>) -> Response {
            Response { status: 200, content_type: String::new(), body: Vec::new() }
        }

        fn happened(&mut self, window: u64, what: Happened) {
            if let (Happened::Closed, Some(closed)) = (what, &self.1) {
                closed.send(window).expect("the test waits");
            }
        }

        fn chosen(&mut self, _: u64) {}

        fn pressed(&mut self, _: u64) {}

        fn refused(&mut self, _: u64, _: hotkey::Refusal) {}

        fn next(&mut self) -> Option<(u64, Act)> {
            (self.0)()
        }
    }

    /// Without a window, `run` ends by itself.
    fn run_without_a_window() -> Result<(), Error> {
        run(&APP, Box::new(Asked(|| None, None)))
    }

    fn unseen(parent: Option<u64>) -> Act {
        let (title, size, min_size) = (String::new(), (200.0, 100.0), (1.0, 1.0));
        Act::Open(Window { title, size, min_size, resizable: true, title_bar: true, visible: false, parent })
    }

    #[test]
    fn one_program_runs_at_a_time_whatever_the_thread() {
        let _turn = turn();
        for _ in 0..2 {
            let (answer, second) = channel();
            let ask = move || {
                let result = thread::spawn(run_without_a_window).join().expect("the second run panicked");
                answer.send(result).expect("the test waits");
                None
            };
            assert_eq!(run(&APP, Box::new(Asked(ask, None))), Ok(()));
            assert_eq!(second.recv(), Ok(Err(Error::AlreadyRunning)));
        }
    }

    /// Without `keep_classes`, WebView2 ends the process here.
    #[test]
    fn a_program_runs_after_the_thread_of_the_last_one_has_ended() {
        let _turn = turn();
        for _ in 0..3 {
            assert_eq!(thread::spawn(run_without_a_window).join().expect("no panic"), Ok(()));
        }
    }

    #[test]
    fn a_program_that_panics_does_not_keep_the_next_one_from_running() {
        let _turn = turn();
        let mut to_do = vec![(1, unseen(None))];
        let ask = move || Some(to_do.pop().expect("the test's own panic"));
        assert!(catch_unwind(AssertUnwindSafe(|| run(&APP, Box::new(Asked(ask, None))))).is_err());
        assert_eq!(run_without_a_window(), Ok(()));
        assert_eq!(thread::spawn(run_without_a_window).join().expect("no panic is left"), Ok(()));
    }

    /// As on macOS. Windows itself closes a child with its parent.
    #[test]
    fn quit_closes_a_window_and_its_child_without_telling_the_program() {
        let _turn = turn();
        let (closed, heard) = channel();
        let mut to_do = vec![(2, unseen(Some(1))), (1, unseen(None))];
        let ask = move || to_do.pop().or_else(|| {
            quit();
            None
        });
        assert_eq!(run(&APP, Box::new(Asked(ask, Some(closed)))), Ok(()));
        assert_eq!(heard.iter().collect::<Vec<_>>(), []);
    }

    /// `PROCESSENTRY32W`
    #[repr(C)]
    struct Entry {
        size: u32,
        _uses: u32,
        process: u32,
        _heap: usize,
        _module: u32,
        _threads: u32,
        parent: u32,
        _priority: i32,
        _flags: u32,
        name: [u16; 260],
    }

    #[link(name = "kernel32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn CreateToolhelp32Snapshot(what: u32, process: u32) -> isize;
        fn Process32FirstW(list: isize, entry: *mut Entry) -> i32;
        fn Process32NextW(list: isize, entry: *mut Entry) -> i32;
        fn CloseHandle(handle: isize) -> i32;
    }

    /// The processes of WebView2 that this one has made and that live.
    fn made_by_us() -> Vec<u32> {
        const PROCESSES: u32 = 2;
        let mut entry = Entry {
            size: size_of::<Entry>() as u32,
            _uses: 0,
            process: 0,
            _heap: 0,
            _module: 0,
            _threads: 0,
            parent: 0,
            _priority: 0,
            _flags: 0,
            name: [0; 260],
        };
        let mut found = Vec::new();
        // SAFETY: `entry` says its size and is valid for each call. The list is closed once, after its last use.
        unsafe {
            let list = CreateToolhelp32Snapshot(PROCESSES, 0);
            let mut more = Process32FirstW(list, &mut entry);
            while more != 0 {
                let name = String::from_utf16_lossy(&entry.name);
                if entry.parent == std::process::id() && name.starts_with("msedgewebview2.exe") {
                    found.push(entry.process);
                }
                more = Process32NextW(list, &mut entry);
            }
            CloseHandle(list);
        }
        found
    }

    /// Waits until one that WebView2 has made is there, or none is, and says when that was.
    fn when(there: bool, longest: Duration) -> Option<Instant> {
        let began = Instant::now();
        while began.elapsed() < longest {
            if made_by_us().is_empty() != there {
                return Some(Instant::now());
            }
            thread::sleep(Duration::from_millis(5));
        }
        None
    }

    /// WebView2 makes its process asleep and wakes it some milliseconds later. When this process ends in between, that
    /// one sleeps for good, so `run` must not return too soon.
    #[test]
    fn a_program_that_ends_while_webview2_starts_leaves_it_the_time_to_wake_its_process() {
        let _turn = turn();
        for _ in 0..10 {
            // One from an earlier run would be used again.
            when(false, Duration::from_secs(10)).expect("the one from an earlier run ends");
            let made = thread::spawn(|| when(true, Duration::from_secs(1)));
            let mut to_do = vec![(1, unseen(None))];
            let ask = move || to_do.pop().or_else(|| {
                quit();
                None
            });
            assert_eq!(run(&APP, Box::new(Asked(ask, None))), Ok(()));
            let returned = Instant::now();
            // Now and then WebView2 hears early enough that the window is gone, and makes none.
            if let Some(made) = made.join().expect("no panic") {
                return assert!(made + Duration::from_millis(100) <= returned, "returned too soon");
            }
        }
        panic!("WebView2 made no process in 10 runs");
    }
}

#[cfg(windows)]
mod prng {
    use crate::prng::process_prng;

    #[test]
    fn an_empty_buffer_is_success_at_once() {
        assert!(process_prng(&mut []));
    }

    #[test]
    fn the_system_fills_every_byte_of_every_size_and_two_fills_differ() {
        for len in [1usize, 2, 31, 32, 33, 255, 256, 4097, 70_000] {
            let mut buf = vec![0u8; len];
            assert!(process_prng(&mut buf), "ProcessPrng said no for {len} bytes");
            for piece in buf.chunks(4096).filter(|p| p.len() >= 16) {
                assert!(piece.iter().any(|&b| b != 0), "a piece of a {len}-byte fill was left empty");
            }
            // The very end, so that a call that fills too little is seen at once.
            let tail = &buf[len.saturating_sub(16)..];
            assert!(len < 16 || tail.iter().any(|&b| b != 0), "the end of {len} bytes was not written");
        }
        let mut a = [0u8; 32];
        let mut b = [0u8; 32];
        assert!(process_prng(&mut a) && process_prng(&mut b));
        assert_ne!(a, b, "two 32-byte fills were equal (chance 2^-256)");
        assert_ne!(a, [0u8; 32]);
    }

    #[test]
    fn a_large_buffer_is_filled_by_one_call_and_about_half_of_its_bits_are_ones() {
        let len = 33 << 20;
        let mut buf = vec![0u8; len];
        assert!(process_prng(&mut buf));
        let tail = &buf[len - (1 << 20)..];
        assert!(tail.chunks(4096).all(|p| p.iter().any(|&b| b != 0)), "the end was not written");
        // 4,194,304 of 8,388,608 bits, a standard deviation of 1,448, six deviations allowed (as in
        // `crypto::random`): finds a source that is broken in an obvious way, nothing finer.
        let ones: u64 = tail.iter().map(|b| u64::from(b.count_ones())).sum();
        assert!(ones.abs_diff(4_194_304) < 8_700, "{ones} one bits in a MiB");
    }
}

#[cfg(windows)]
#[test]
fn webview_origin_and_content_type_guards() {
    use crate::webview::{origin_of, valid_content_type};
    assert_eq!(origin_of("app://localhost/index.html"), "app://localhost");
    assert_eq!(origin_of("app://localhost?mode=1"), "app://localhost");
    assert_eq!(origin_of("app://localhost#top"), "app://localhost");
    assert!(valid_content_type("text/html; charset=utf-8"));
    assert!(valid_content_type("text/plain\t; charset=utf-8"));
    for bad in ["text/plain\r\nCache-Control: public", "text/plain\nX: 1", "text/plain\0", "text/\x0bplain", "text/\x7f"] {
        assert!(!valid_content_type(bad), "{bad:?}");
    }
}

#[cfg(windows)]
#[test]
fn webview_missing_body_is_empty_and_read_failure_is_refused() {
    use crate::webview::{read_all, read_request_body};
    assert_eq!(read_request_body::<()>(None, |_| None), Some(Vec::new()));
    assert_eq!(read_request_body(Some(b"hello".as_slice()), |b| Some(b.to_vec())), Some(b"hello".to_vec()));
    assert_eq!(read_request_body(Some(()), |_| None), None);

    // Multi-chunk body ending at EOF (`got == 0`) succeeds.
    let chunks: &[&[u8]] = &[b"hel", b"lo", b""];
    let mut i = 0;
    let got = read_all(|buf| {
        let chunk = chunks[i];
        i += 1;
        buf[..chunk.len()].copy_from_slice(chunk);
        (0, chunk.len())
    });
    assert_eq!(got, Some(b"hello".to_vec()));

    // A read error after partial bytes returns `None` instead of a truncated body.
    let mut step = 0;
    let failed = read_all(|buf| {
        step += 1;
        if step == 1 {
            buf[..3].copy_from_slice(b"abc");
            (0, 3)
        } else {
            (-1, 0)
        }
    });
    assert_eq!(failed, None);
    assert_eq!(read_request_body(Some(()), |_| failed), None);
}

#[cfg(windows)]
mod windows_kit;

#[cfg(windows)]
mod window_commands;
#[cfg(windows)]
mod window_looks;
#[cfg(windows)]
mod window_places;
