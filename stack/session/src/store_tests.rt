//! The properties the `store` module claims: create, look up, renew, delete
//! one, delete all of one user; the bound, the expiry, the edges.

// stack/controls.py's run() collects failure lines only for test paths that
// end in `tests::name` (the regex in run()). Every test of this file lives in
// the nested `mod tests` below so that a failing one is reported there; the
// first test inside it checks that arrangement.

#[cfg(test)]
mod tests {
    use crate::base64url;
    use crate::cookie::Cookies;
    use crate::signed::{self, Keys, Policy};
    use crate::store::{Error, Memory, Session, Store, DEFAULT_MAX, ID_BYTES};
    use std::collections::BTreeMap;
    use std::sync::Arc;

    const NOW: u64 = 1_000_000;

    fn random(byte: u8) -> [u8; ID_BYTES] {
        [byte; ID_BYTES]
    }

    fn memory() -> Memory {
        Memory::new(10)
    }

    // controls.py reads the failure lines of this file

    #[test]
    fn the_tests_of_this_file_are_named_under_tests_so_controls_py_reads_them() {
        // stack/controls.py run() collects failure lines with a regex that
        // only matches test paths ending in `tests::name` (see the regex in
        // run()). A test of this file is named `<module path>::<test name>`,
        // so this module's path must end in `store_tests::tests`: if the
        // tests ever move out of the nested `mod tests`, this test fails.
        assert!(module_path!().ends_with("store_tests::tests"), "{}", module_path!());
    }

    // create and get

    #[test]
    fn a_created_session_is_found_and_knows_its_user_and_expiry() {
        let store = memory();
        let id = store.create_with("user=42", &random(7), NOW, 600).unwrap();
        assert_eq!(id, base64url::encode(&random(7)));
        assert_eq!(store.get(&id, NOW).unwrap(), Session { user: "user=42".to_string(), expires: NOW + 600 });
        // The same id is not created twice.
        assert_eq!(store.create_with("user=42", &random(7), NOW, 600), Err(Error::Duplicate));
        // Another user, another id.
        let other = store.create_with("user=43", &random(8), NOW, 600).unwrap();
        assert_ne!(id, other);
        assert_eq!(store.get(&other, NOW).unwrap().user, "user=43");
        assert_eq!(store.len(), 2);
    }

    #[test]
    fn an_unknown_id_is_not_a_session() {
        let store = memory();
        assert_eq!(store.get("no-such-id", NOW), None);
        assert!(store.is_empty());
    }

    #[test]
    fn create_reads_the_random_source_and_makes_a_fresh_id() {
        let store = memory();
        let a = store.create("user=42", NOW, 600).unwrap();
        let b = store.create("user=42", NOW, 600).unwrap();
        assert_ne!(a, b, "two ids from the random source were equal");
        // The id is base64url of 16 bytes: 22 characters, no padding.
        assert_eq!(a.len(), base64url::encoded_len(ID_BYTES));
        assert_eq!(base64url::decode(&a).unwrap().len(), ID_BYTES);
        assert_eq!(base64url::decode(&b).unwrap().len(), ID_BYTES);
        assert_eq!(store.get(&a, NOW).unwrap().user, "user=42");
        assert_eq!(store.get(&b, NOW).unwrap().user, "user=42");
    }

    // the bound

    #[test]
    fn the_store_is_bounded_and_expired_sessions_free_their_place() {
        let store = Memory::new(2);
        let a = store.create_with("u1", &random(1), NOW, 10).unwrap();
        // `b` outlives `a`: still live at `NOW + 11`, when `a` has expired.
        let b = store.create_with("u2", &random(2), NOW, 100).unwrap();
        // Full: a third live session is refused.
        assert_eq!(store.create_with("u3", &random(3), NOW, 10), Err(Error::Full));
        // `a` expires; its place is free at once.
        assert_eq!(store.get(&a, NOW + 11), None);
        let c = store.create_with("u3", &random(3), NOW + 11, 10).unwrap();
        assert!(store.get(&c, NOW + 11).is_some());
        assert!(store.get(&b, NOW + 11).is_some());
        // Even without a lookup, `create` purges expired sessions first.
        let store = Memory::new(2);
        let a = store.create_with("u1", &random(1), NOW, 10).unwrap();
        let _ = store.create_with("u2", &random(2), NOW, 10).unwrap();
        let c = store.create_with("u3", &random(3), NOW + 11, 10).unwrap();
        assert!(store.get(&c, NOW + 11).is_some());
        assert_eq!(store.get(&a, NOW + 11), None);
    }

    #[test]
    fn a_new_session_drops_the_expired_ones_and_no_other() {
        // The store beside a plain map that is looked through whole for each new session.
        let store = memory();
        let mut plain: BTreeMap<String, u64> = BTreeMap::new();
        let mut now = NOW;
        for step in 0..=255u8 {
            let n = u64::from(step);
            now += [0, 0, 1, 0, 3, 0, 0, 9][step as usize % 8];
            let some = plain.keys().nth(step as usize % 5).cloned();
            match (step % 3, some) {
                (0, Some(id)) => assert_eq!(store.delete(&id), plain.remove(&id).is_some()),
                (1, Some(id)) => {
                    let live = plain[&id] >= now;
                    assert_eq!(store.renew(&id, now, 12), live, "step {step}");
                    if live { plain.insert(id.clone(), plain[&id].max(now + 12)) } else { plain.remove(&id) };
                }
                _ => {}
            }
            plain.retain(|_, expires| now <= *expires);
            let ttl = n * 7 % 20;
            match store.create_with("ada", &random(step), now, ttl) {
                Ok(id) => assert_eq!(plain.insert(id, now + ttl), None),
                Err(why) => assert_eq!((why, plain.len()), (Error::Full, 10), "step {step}"),
            }
            assert_eq!(store.len(), plain.len(), "step {step}");
            assert!(plain.iter().all(|(id, expires)| store.get(id, now).is_some_and(|it| it.expires == *expires)), "step {step}");
        }
    }

    #[test]
    fn a_store_of_zero_holds_nothing() {
        let store = Memory::new(0);
        assert_eq!(store.create_with("u", &random(1), NOW, 10), Err(Error::Full));
        assert!(store.is_empty());
    }

    // malformed input

    #[test]
    fn create_with_refuses_a_random_that_is_not_id_bytes_long() {
        let store = memory();
        for len in [0usize, 1, ID_BYTES - 1, ID_BYTES + 1, 64] {
            assert_eq!(store.create_with("u", &vec![7u8; len], NOW, 10), Err(Error::BadLength), "len {len}");
        }
        assert!(store.is_empty());
        // The right length is accepted.
        assert!(store.create_with("u", &random(7), NOW, 10).is_ok());
    }

    // expiry

    #[test]
    fn a_session_is_live_at_its_expiry_and_gone_the_second_after() {
        let store = memory();
        let id = store.create_with("u", &random(1), NOW, 600).unwrap();
        // Live at every second up to and including `expires`.
        for now in [NOW, NOW + 1, NOW + 599, NOW + 600] {
            assert!(store.get(&id, now).is_some(), "at {now}");
        }
        // Gone at `expires + 1`, and the lookup drops it.
        assert_eq!(store.get(&id, NOW + 601), None);
        assert_eq!(store.len(), 0);
        // A ttl of 0 lives only at the second it was created.
        let id = store.create_with("u", &random(2), NOW, 0).unwrap();
        assert!(store.get(&id, NOW).is_some());
        assert_eq!(store.get(&id, NOW + 1), None);
    }

    #[test]
    fn time_near_the_end_of_the_range_does_not_wrap() {
        let store = memory();
        let id = store.create_with("u", &random(1), u64::MAX - 10, 20).unwrap();
        // `expires` saturates at `u64::MAX`; the session is live there.
        assert!(store.get(&id, u64::MAX).is_some());
        let id = store.create_with("u", &random(2), u64::MAX, 0).unwrap();
        assert!(store.get(&id, u64::MAX).is_some());
    }

    // renew

    #[test]
    fn renew_extends_the_expiry_and_refuses_an_unknown_or_expired_id() {
        let store = memory();
        let id = store.create_with("u", &random(1), NOW, 100).unwrap();
        // Renew before expiry: the new expiry is `now + ttl`.
        assert!(store.renew(&id, NOW + 50, 200));
        assert_eq!(store.get(&id, NOW + 50).unwrap().expires, NOW + 250);
        assert!(store.get(&id, NOW + 250).is_some());
        assert_eq!(store.get(&id, NOW + 251), None);
        // Renewing an unknown id is `false`.
        assert!(!store.renew("no-such-id", NOW, 100));
        // Renewing a stored-but-expired id is `false` and drops it.
        let id = store.create_with("u", &random(2), NOW, 10).unwrap();
        assert!(!store.renew(&id, NOW + 11, 100));
        assert_eq!(store.len(), 0);
    }

    #[test]
    fn renew_never_shortens_a_live_session() {
        let store = memory();
        // A long session renewed at once with a much shorter ttl: the expiry
        // stays at the original one, it is not cut to `now + ttl`.
        let id = store.create_with("u", &random(1), NOW, 10_000).unwrap();
        assert!(store.renew(&id, NOW, 10));
        assert_eq!(store.get(&id, NOW + 5_000).unwrap().expires, NOW + 10_000);
        assert!(store.get(&id, NOW + 10_000).is_some());
        // A renew with a longer ttl still extends the session to `now + ttl`.
        assert!(store.renew(&id, NOW + 1_000, 20_000));
        assert_eq!(store.get(&id, NOW + 1_000).unwrap().expires, NOW + 21_000);
        // The edges of the new expiry: live at it, gone the second after.
        assert!(store.get(&id, NOW + 21_000).is_some());
        assert_eq!(store.get(&id, NOW + 21_001), None);
    }

    // delete one

    #[test]
    fn delete_forgets_one_session_and_says_whether_it_was_there() {
        let store = memory();
        let a = store.create_with("u1", &random(1), NOW, 100).unwrap();
        let b = store.create_with("u2", &random(2), NOW, 100).unwrap();
        assert!(store.delete(&a));
        assert!(!store.delete(&a), "deleting twice is not there a second time");
        assert!(!store.delete("no-such-id"));
        assert_eq!(store.get(&a, NOW), None);
        assert!(store.get(&b, NOW).is_some());
        assert_eq!(store.len(), 1);
    }

    // delete all of one user

    #[test]
    fn delete_all_forgets_every_session_of_one_user_and_no_other() {
        let store = memory();
        let a = store.create_with("u1", &random(1), NOW, 100).unwrap();
        let b = store.create_with("u1", &random(2), NOW, 100).unwrap();
        let c = store.create_with("u2", &random(3), NOW, 100).unwrap();
        assert_eq!(store.delete_all("u1"), 2);
        assert_eq!(store.get(&a, NOW), None);
        assert_eq!(store.get(&b, NOW), None);
        assert!(store.get(&c, NOW).is_some());
        // Deleting a user with no sessions forgets nothing.
        assert_eq!(store.delete_all("u1"), 0);
        assert_eq!(store.delete_all("nobody"), 0);
        assert_eq!(store.len(), 1);
    }

    // the logout flow of the README, through a signed cookie

    #[test]
    fn a_logout_deletes_the_id_so_a_replayed_cookie_is_no_session() {
        let keys = Keys::new(&[&[7u8; 32]]).unwrap();
        let policy = Policy::new(600);
        let store = memory();
        // Log in: a new id, signed into the cookie payload.
        let id = store.create_with("user=42", &random(7), NOW, 600).unwrap();
        let cookie = signed::issue(&keys, "__Host-sid", id.as_bytes(), NOW, &policy).unwrap();
        let field = cookie.build().unwrap();
        let value = field.split_once('=').unwrap().1.split(';').next().unwrap();
        // A later request: read the cookie, then look the id up on the server.
        let read = |now: u64| -> Option<Session> {
            let cookies = Cookies::parse(&format!("__Host-sid={value}"));
            let verified = signed::read(&keys, "__Host-sid", &cookies, now, &policy).ok()?;
            let sid = String::from_utf8(verified.payload).ok()?;
            store.get(&sid, now)
        };
        assert_eq!(read(NOW + 60).unwrap().user, "user=42");
        // Logout: the server forgets the id and sends `SetCookie::delete`.
        assert!(store.delete(&id));
        assert_eq!(read(NOW + 60), None, "a replayed cookie is no session after logout");
        // The signed value itself is still valid; only the server's list says no.
        let cookies = Cookies::parse(&format!("__Host-sid={value}"));
        assert!(signed::read(&keys, "__Host-sid", &cookies, NOW + 60, &policy).is_ok());
        // A new login makes a new id; the old one stays forgotten.
        let id2 = store.create_with("user=42", &random(8), NOW + 60, 600).unwrap();
        assert_ne!(id, id2);
        assert_eq!(store.get(&id, NOW + 60), None);
        assert!(store.get(&id2, NOW + 60).is_some());
    }

    // thread safety

    #[test]
    fn the_store_is_shared_between_threads() {
        let store = Arc::new(Memory::new(1000));
        let mut threads = Vec::new();
        for t in 0..8u8 {
            let store = Arc::clone(&store);
            threads.push(std::thread::spawn(move || {
                for i in 0..50u8 {
                    let mut random = [t; ID_BYTES];
                    random[0] = i;
                    let id = store.create_with("user", &random, NOW, 600).unwrap();
                    assert!(store.get(&id, NOW).is_some());
                    assert!(store.renew(&id, NOW + 1, 600));
                    assert!(store.delete(&id));
                }
            }));
        }
        for thread in threads {
            thread.join().unwrap();
        }
        assert!(store.is_empty());
    }

    // the defaults

    #[test]
    fn the_default_bound_is_the_documented_one() {
        let store = Memory::with_default_max();
        assert_eq!(store.len(), 0);
        assert_eq!(DEFAULT_MAX, 10_000);
        // A session can be created in a default store.
        let id = store.create_with("u", &random(1), NOW, 10).unwrap();
        assert!(store.get(&id, NOW).is_some());
    }
}
