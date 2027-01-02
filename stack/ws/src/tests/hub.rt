use crate::decode::Message;
use crate::hub::{Error, Hub, Limits, Subscriber};
use std::collections::BTreeSet;
use std::thread;

fn text(s: &str) -> Message {
    Message::Text(s.to_string())
}

fn binary(b: &[u8]) -> Message {
    Message::Binary(b.to_vec())
}

/// A hub with roomy limits, for the behavior tests.
fn roomy_hub() -> Hub {
    Hub::new(Limits::new(16, 16, 16, 1 << 20))
}

#[test]
fn a_message_published_to_a_room_reaches_every_subscriber_in_order() {
    let hub = roomy_hub();
    let a = hub.join("chat").unwrap();
    let b = hub.join("chat").unwrap();
    let c = hub.join("other").unwrap();
    hub.publish("chat", text("one")).unwrap();
    hub.publish("chat", text("two")).unwrap();
    assert_eq!(a.take(), Some(text("one")));
    assert_eq!(a.take(), Some(text("two")));
    assert_eq!(a.take(), None);
    assert_eq!(b.take(), Some(text("one")));
    assert_eq!(b.take(), Some(text("two")));
    assert_eq!(b.take(), None);
    assert_eq!(c.take(), None, "another room gets nothing");
    assert!(!a.is_dropped());
    assert!(!b.is_dropped());
}

#[test]
fn a_subscriber_can_be_in_several_rooms() {
    let hub = roomy_hub();
    let sub = hub.join("a").unwrap();
    sub.join("b").unwrap();
    let other = hub.join("b").unwrap();
    assert_eq!(sub.rooms(), vec!["a".to_string(), "b".to_string()]);
    assert_eq!(other.rooms(), vec!["b".to_string()]);
    hub.publish("a", text("to a")).unwrap();
    hub.publish("b", text("to b")).unwrap();
    // One queue for both rooms: the messages land in publish order.
    assert_eq!(sub.take(), Some(text("to a")));
    assert_eq!(sub.take(), Some(text("to b")));
    assert_eq!(sub.take(), None);
    assert_eq!(other.take(), Some(text("to b")));
    assert_eq!(other.take(), None);
    // Joining a room the subscriber is already in changes nothing.
    sub.join("a").unwrap();
    assert_eq!(hub.subscribers_in("a"), 1);
    assert_eq!(hub.subscribers_in("b"), 2);
    // Leaving removes from every room at once.
    sub.leave();
    assert!(sub.rooms().is_empty());
    assert_eq!(hub.subscribers_in("a"), 0);
    assert_eq!(hub.subscribers_in("b"), 1, "other is still in b");
    assert_eq!(hub.rooms(), vec!["b".to_string()], "a was freed");
}

#[test]
fn leave_and_remove_free_empty_rooms() {
    let hub = roomy_hub();
    let a = hub.join("room").unwrap();
    let b = hub.join("room").unwrap();
    assert_eq!(hub.rooms(), vec!["room".to_string()]);
    a.leave();
    assert_eq!(hub.rooms(), vec!["room".to_string()], "b is still there");
    hub.remove(&b);
    assert!(hub.rooms().is_empty(), "the room is freed");
    assert_eq!(hub.subscribers_in("room"), 0);
    // Leaving keeps the queued messages: they are still taken.
    let hub2 = roomy_hub();
    let sub = hub2.join("room").unwrap();
    hub2.publish("room", text("kept")).unwrap();
    sub.leave();
    assert_eq!(sub.take(), Some(text("kept")), "queued messages survive leaving");
    assert_eq!(sub.take(), None);
    assert!(!sub.is_dropped());
    assert!(hub2.rooms().is_empty(), "the room was freed by the leave");
    // Removing, unlike leaving, drops the queue: the subscriber is inert.
    let hub3 = roomy_hub();
    let sub = hub3.join("room").unwrap();
    hub3.publish("room", text("kept")).unwrap();
    hub3.remove(&sub);
    assert_eq!(sub.take(), None, "remove drops the queue");
    assert!(!sub.is_dropped());
    assert!(hub3.rooms().is_empty());
}

#[test]
fn removing_a_subscriber_of_another_hub_changes_nothing() {
    let other_hub = roomy_hub();
    let hub = roomy_hub();
    let sub = other_hub.join("room").unwrap();
    other_hub.publish("room", text("kept")).unwrap();
    hub.remove(&sub);
    assert_eq!(sub.take(), Some(text("kept")), "the other hub's subscriber is untouched");
    assert_eq!(other_hub.subscribers_in("room"), 1);
    assert!(hub.rooms().is_empty());
}

#[test]
fn a_slow_subscriber_is_dropped_when_its_queue_is_full_and_told_so() {
    let hub = Hub::new(Limits::new(16, 16, 2, 1 << 20));
    let slow = hub.join("room").unwrap();
    let fast = hub.join("room").unwrap();
    hub.publish("room", text("one")).unwrap();
    hub.publish("room", text("two")).unwrap();
    // The fast subscriber keeps up: it takes what it is given.
    assert_eq!(fast.take(), Some(text("one")));
    assert_eq!(fast.take(), Some(text("two")));
    assert_eq!(slow.queued(), 2);
    // The queue is full: the next publish drops the slow subscriber.
    hub.publish("room", text("three")).unwrap();
    assert!(slow.is_dropped(), "told so");
    assert!(!fast.is_dropped());
    assert_eq!(hub.subscribers_in("room"), 1, "only fast remains");
    // The dropped subscriber keeps the messages already queued.
    assert_eq!(slow.take(), Some(text("one")));
    assert_eq!(slow.take(), Some(text("two")));
    assert_eq!(slow.take(), None, "and nothing new arrives");
    // The fast subscriber got all three.
    assert_eq!(fast.take(), Some(text("three")));
    assert_eq!(fast.take(), None);
    // A dropped subscriber that was alone in the room frees it.
    let hub = Hub::new(Limits::new(16, 16, 1, 1 << 20));
    let alone = hub.join("lonely").unwrap();
    hub.publish("lonely", text("one")).unwrap();
    hub.publish("lonely", text("two")).unwrap();
    assert!(alone.is_dropped());
    assert!(hub.rooms().is_empty(), "the room is freed");
}

#[test]
fn a_subscriber_dropped_from_one_room_can_still_receive_from_another() {
    let hub = Hub::new(Limits::new(16, 16, 1, 1 << 20));
    let sub = hub.join("a").unwrap();
    sub.join("b").unwrap();
    let other = hub.join("a").unwrap();
    hub.publish("a", text("one")).unwrap();
    assert_eq!(other.take(), Some(text("one")), "other keeps up");
    // sub's queue still holds "one": the next publish to a drops it from a.
    hub.publish("a", text("two")).unwrap();
    assert!(sub.is_dropped());
    assert!(!other.is_dropped());
    assert_eq!(hub.subscribers_in("a"), 1, "only other remains in a");
    assert_eq!(sub.take(), Some(text("one")), "the queued message is kept");
    assert_eq!(sub.take(), None);
    // sub is still in b, and its queue is empty again.
    hub.publish("b", text("three")).unwrap();
    assert_eq!(sub.take(), Some(text("three")));
    assert_eq!(hub.subscribers_in("b"), 1);
}

#[test]
fn the_limits_are_enforced() {
    // Rooms.
    let hub = Hub::new(Limits::new(2, 16, 16, 1 << 20));
    // The handles are kept: a handle that is dropped gives its place back.
    let _a = hub.join("a").unwrap();
    let _b = hub.join("b").unwrap();
    assert_eq!(hub.join("c").unwrap_err(), Error::TooManyRooms);
    // A room that already exists can still take subscribers past max_rooms.
    assert!(hub.join("a").is_ok());
    // Subscribers in a room.
    let hub = Hub::new(Limits::new(16, 2, 16, 1 << 20));
    let _first = hub.join("room").unwrap();
    let _second = hub.join("room").unwrap();
    assert_eq!(hub.join("room").unwrap_err(), Error::TooManySubscribers);
    // A zero subscriber limit refuses even a new room.
    let hub = Hub::new(Limits::new(16, 0, 16, 1 << 20));
    assert_eq!(hub.join("room").unwrap_err(), Error::TooManySubscribers);
    // A zero room limit refuses every room.
    let hub = Hub::new(Limits::new(0, 16, 16, 1 << 20));
    assert_eq!(hub.join("room").unwrap_err(), Error::TooManyRooms);
    // Joining another room with an existing subscriber is limited too.
    let hub = Hub::new(Limits::new(1, 16, 16, 1 << 20));
    let sub = hub.join("a").unwrap();
    assert_eq!(sub.join("b").unwrap_err(), Error::TooManyRooms);
    let hub = Hub::new(Limits::new(16, 1, 16, 1 << 20));
    let in_a = hub.join("a").unwrap();
    let in_b = hub.join("b").unwrap();
    assert_eq!(in_b.join("a").unwrap_err(), Error::TooManySubscribers);
    assert_eq!(in_a.rooms(), vec!["a".to_string()], "the refused join changed nothing");
    // Queue: a full queue drops the subscriber, it is not an error to publish.
    let hub = Hub::new(Limits::new(16, 16, 1, 1 << 20));
    let sub = hub.join("room").unwrap();
    hub.publish("room", text("one")).unwrap();
    hub.publish("room", text("two")).unwrap();
    assert!(sub.is_dropped());
    // Message bytes.
    let hub = Hub::new(Limits::new(16, 16, 16, 4));
    let _sub = hub.join("room").unwrap();
    assert_eq!(hub.publish("room", text("four")), Ok(()));
    assert_eq!(hub.publish("room", text("five!")), Err(Error::MessageTooBig));
    assert_eq!(hub.publish("room", binary(&[1, 2, 3, 4, 5])), Err(Error::MessageTooBig));
    assert_eq!(hub.publish("room", binary(&[1, 2, 3, 4])), Ok(()));
    // A zero byte limit refuses every non-empty message but not an empty one.
    let hub = Hub::new(Limits::new(16, 16, 16, 0));
    let _sub = hub.join("room").unwrap();
    assert_eq!(hub.publish("room", text("")), Ok(()));
    assert_eq!(hub.publish("room", text("x")), Err(Error::MessageTooBig));
}

#[test]
fn publishing_to_a_room_that_does_not_exist_is_refused() {
    let hub = roomy_hub();
    assert_eq!(hub.publish("nope", text("x")), Err(Error::NoSuchRoom));
    let sub = hub.join("room").unwrap();
    sub.leave();
    assert_eq!(hub.publish("room", text("x")), Err(Error::NoSuchRoom), "the room was freed");
}

#[test]
fn a_zero_sized_queue_drops_every_subscriber_on_the_first_publish() {
    let hub = Hub::new(Limits::new(16, 16, 0, 1 << 20));
    let sub = hub.join("room").unwrap();
    hub.publish("room", text("x")).unwrap();
    assert!(sub.is_dropped());
    assert_eq!(sub.take(), None, "nothing was ever queued");
    assert!(hub.rooms().is_empty(), "the room is freed");
}

#[test]
fn many_threads_publish_without_losing_a_message() {
    // A queue big enough for every message: 4 publishers x 50 messages = 200.
    let hub = Hub::new(Limits::new(16, 16, 256, 1 << 20));
    let publishers = 4;
    let subscribers = 8;
    let per_publisher = 50;
    let subs: Vec<Subscriber> = (0..subscribers).map(|_| hub.join("room").unwrap()).collect();
    let mut handles = Vec::new();
    for p in 0..publishers {
        let hub = hub.clone();
        handles.push(thread::spawn(move || {
            for i in 0..per_publisher {
                hub.publish("room", text(&format!("{p}:{i}"))).unwrap();
            }
        }));
    }
    for handle in handles {
        handle.join().unwrap();
    }
    let total = publishers * per_publisher;
    for sub in &subs {
        let mut seen = Vec::new();
        while let Some(message) = sub.take() {
            seen.push(message);
        }
        assert_eq!(seen.len(), total, "every subscriber got every message");
        // Each message is unique: p:i.
        let mut unique = std::collections::HashSet::new();
        for message in seen {
            let Message::Text(s) = message else { panic!("expected text") };
            assert!(unique.insert(s), "no duplicates");
        }
        assert_eq!(unique.len(), total);
    }
}

#[test]
fn a_slow_thread_does_not_block_the_publishers() {
    let hub = Hub::new(Limits::new(16, 16, 4, 1 << 20));
    let slow = hub.join("room").unwrap();
    let fast = hub.join("room").unwrap();
    // The publisher never waits for the slow subscriber, which never takes:
    // it keeps the fast subscriber's queue drained as it goes.
    let publisher = {
        let hub = hub.clone();
        let fast = fast.clone();
        thread::spawn(move || {
            for i in 0..20 {
                hub.publish("room", text(&format!("msg {i}"))).unwrap();
                assert_eq!(fast.take(), Some(text(&format!("msg {i}"))), "fast keeps up");
            }
        })
    };
    publisher.join().unwrap();
    assert!(slow.is_dropped(), "the slow subscriber was dropped, not blocking");
    assert!(!fast.is_dropped());
    assert_eq!(hub.subscribers_in("room"), 1, "only fast remains");
    // The slow one kept only the first four.
    let mut kept = Vec::new();
    while let Some(message) = slow.take() {
        kept.push(message);
    }
    assert_eq!(kept, vec![text("msg 0"), text("msg 1"), text("msg 2"), text("msg 3")]);
    // The fast subscriber took every message as it came.
    assert_eq!(fast.take(), None);
}

#[test]
fn joining_and_leaving_from_many_threads_is_safe() {
    let hub = roomy_hub();
    let mut handles = Vec::new();
    for i in 0..16 {
        let hub = hub.clone();
        handles.push(thread::spawn(move || {
            let room = format!("room-{}", i % 4);
            let sub = hub.join(&room).unwrap();
            hub.publish(&room, text(&format!("from {i}"))).unwrap();
            sub.leave();
        }));
    }
    for handle in handles {
        handle.join().unwrap();
    }
    // Every room was freed by the leaves.
    assert!(hub.rooms().is_empty());
}

#[test]
fn wait_gets_a_message_published_while_it_waits() {
    let hub = roomy_hub();
    let sub = hub.join("chat").unwrap();
    let publisher = hub.clone();
    let thread = thread::spawn(move || {
        thread::sleep(std::time::Duration::from_millis(50));
        publisher.publish("chat", text("late")).unwrap();
    });
    assert_eq!(sub.wait(std::time::Duration::from_secs(10)), Some(text("late")));
    thread.join().unwrap();
}

#[test]
fn wait_gives_up_after_its_time_and_at_once_for_a_dropped_subscriber() {
    let hub = Hub::new(Limits::new(1, 1, 0, 16));
    let sub = hub.join("chat").unwrap();
    assert_eq!(sub.wait(std::time::Duration::from_millis(20)), None);
    hub.publish("chat", text("x")).unwrap();
    assert!(sub.is_dropped());
    let start = std::time::Instant::now();
    assert_eq!(sub.wait(std::time::Duration::from_secs(10)), None);
    assert!(start.elapsed() < std::time::Duration::from_secs(5));
}

#[test]
fn a_dropped_subscriber_can_join_again() {
    let hub = crate::hub::Hub::new(crate::hub::Limits::new(4, 4, 2, 64));
    let subscriber = hub.join("chat").unwrap();
    let text = || crate::decode::Message::Text("x".to_string());
    for _ in 0..3 {
        let _ = hub.publish("chat", text());
    }
    assert!(subscriber.is_dropped());
    assert!(subscriber.take().is_some() && subscriber.take().is_some());
    subscriber.join("chat").unwrap();
    assert!(!subscriber.is_dropped());
    // An empty queue is waited on again, not given up at once.
    let started = std::time::Instant::now();
    assert!(subscriber.wait(std::time::Duration::from_millis(100)).is_none());
    assert!(started.elapsed() >= std::time::Duration::from_millis(90), "{:?}", started.elapsed());
}

#[test]
fn a_subscriber_dropped_without_leave_gives_up_its_place() {
    let hub = roomy_hub();
    let a = hub.join("room").unwrap();
    let b = hub.join("room").unwrap();
    a.join("other").unwrap();
    assert_eq!((hub.subscribers_in("room"), hub.subscribers_in("other")), (2, 1));
    drop(a);
    assert_eq!((hub.subscribers_in("room"), hub.subscribers_in("other")), (1, 0));
    assert_eq!(hub.rooms(), vec!["room".to_string()], "the room `a` was alone in is freed");
    // What `b` has is untouched.
    hub.publish("room", text("hi")).unwrap();
    assert_eq!(b.take(), Some(text("hi")));
    drop(b);
    assert!(hub.rooms().is_empty());
    assert_eq!(hub.publish("room", text("late")), Err(Error::NoSuchRoom));
}

#[test]
fn a_place_is_free_for_a_new_subscriber_once_the_old_one_is_dropped() {
    // The limits count the places that are held: a handle that goes away
    // must give its place back, or the room fills with ghosts.
    let hub = Hub::new(Limits::new(1, 2, 16, 1 << 20));
    for _ in 0..50 {
        let _a = hub.join("room").unwrap();
        let _b = hub.join("room").unwrap();
        assert_eq!(hub.join("room").unwrap_err(), Error::TooManySubscribers);
    }
    assert!(hub.rooms().is_empty());
    let _c = hub.join("other").unwrap();
}

#[test]
fn the_place_is_kept_while_any_clone_of_the_handle_lives() {
    let hub = roomy_hub();
    let a = hub.join("room").unwrap();
    let copy = a.clone();
    drop(a);
    assert_eq!(hub.subscribers_in("room"), 1, "a clone still holds it");
    hub.publish("room", text("x")).unwrap();
    assert_eq!(copy.take(), Some(text("x")));
    drop(copy);
    assert_eq!(hub.subscribers_in("room"), 0);
    // A handle that left on its own, or was removed, is dropped without harm.
    let b = hub.join("room").unwrap();
    b.leave();
    drop(b);
    let c = hub.join("room").unwrap();
    hub.remove(&c);
    drop(c);
    assert!(hub.rooms().is_empty());
}

#[test]
fn a_handle_dropped_on_another_thread_while_publishing_does_not_deadlock() {
    use std::sync::mpsc;
    use std::time::Duration;
    let hub = Hub::new(Limits::new(4, 64, 1_000_000, 1 << 20));
    let (done, finished) = mpsc::channel();
    let publisher = {
        let (hub, done) = (hub.clone(), done.clone());
        thread::spawn(move || {
            for i in 0..20_000 {
                let _ = hub.publish("room", text(&i.to_string()));
            }
            done.send("publisher").unwrap();
        })
    };
    let droppers: Vec<_> = (0..4)
        .map(|_| {
            let (hub, done) = (hub.clone(), done.clone());
            thread::spawn(move || {
                for _ in 0..2_000 {
                    // A handle joins, is cloned, and every clone is dropped
                    // while the publisher goes on.
                    if let Ok(sub) = hub.join("room") {
                        let copy = sub.clone();
                        drop(sub);
                        let _ = copy.take();
                        drop(copy);
                    }
                }
                done.send("dropper").unwrap();
            })
        })
        .collect();
    drop(done);
    for _ in 0..5 {
        finished.recv_timeout(Duration::from_secs(60)).expect("no thread is stuck in a lock");
    }
    publisher.join().unwrap();
    for dropper in droppers {
        dropper.join().unwrap();
    }
    assert!(hub.rooms().is_empty(), "every handle was dropped, so every place is free");
}

#[test]
fn a_handle_dropped_between_two_publishes_is_not_sent_the_second() {
    let hub = roomy_hub();
    let keep = hub.join("room").unwrap();
    let gone = hub.join("room").unwrap();
    hub.publish("room", text("one")).unwrap();
    drop(gone);
    hub.publish("room", text("two")).unwrap();
    assert_eq!(keep.queued(), 2);
    assert_eq!(hub.subscribers_in("room"), 1);
}

#[test]
fn a_duplicate_join_in_a_full_room_keeps_the_drop_notice() {
    let hub = Hub::new(Limits::new(2, 1, 1, 100));
    let sub = hub.join("a").unwrap();
    sub.join("b").unwrap();
    hub.publish("a", text("one")).unwrap();
    hub.publish("a", text("two")).unwrap();
    assert!(sub.is_dropped());
    sub.join("b").unwrap(); // Already in b, even though it's full.
    assert!(sub.is_dropped());
    assert_eq!(hub.subscribers_in("b"), 1);
    assert_eq!(sub.take(), Some(text("one")));
    sub.join("a").unwrap();
    assert!(!sub.is_dropped());
}

#[test]
fn a_subscriber_and_its_rooms_agree_after_every_join_drop_and_leave() {
    const ROOMS: [&str; 5] = ["a", "b", "c", "d", "e"];
    let hub = Hub::new(Limits::new(5, 8, 2, 100));
    // Each subscriber beside the rooms it is in and the messages in its queue.
    let mut subs: Vec<(Subscriber, BTreeSet<&str>, usize)> = Vec::new();
    for step in 0..600 {
        let room = ROOMS[step * 7 % 5];
        let at = step * 5 % 7;
        match step * 11 % 13 {
            0 | 1 if subs.len() < 7 => subs.push((hub.join(room).unwrap(), BTreeSet::from([room]), 0)),
            2..=5 if at < subs.len() => {
                subs[at].0.join(room).unwrap();
                subs[at].1.insert(room);
            }
            6 if at < subs.len() => {
                subs[at].0.leave();
                subs[at].1.clear();
            }
            7 if at < subs.len() => drop(subs.remove(at)),
            8 if at < subs.len() => {
                hub.remove(&subs[at].0);
                subs[at].1.clear();
                subs[at].2 = 0;
            }
            _ => {
                let sent = hub.publish(room, text("hi")).is_ok();
                assert_eq!(sent, subs.iter().any(|(_, rooms, _)| rooms.contains(room)), "step {step}");
                for (_, rooms, queued) in subs.iter_mut().filter(|(_, rooms, _)| rooms.contains(room)) {
                    // A full queue: out of this room, and still in the others.
                    if *queued == 2 { rooms.remove(room); } else { *queued += 1; }
                }
            }
        }
        for (sub, rooms, queued) in &subs {
            assert_eq!(sub.rooms(), rooms.iter().copied().collect::<Vec<_>>(), "step {step}");
            assert_eq!(sub.queued(), *queued, "step {step}");
        }
        for room in ROOMS {
            let inside = subs.iter().filter(|(_, rooms, _)| rooms.contains(room)).count();
            assert_eq!(hub.subscribers_in(room), inside, "step {step}");
            assert_eq!(hub.rooms().iter().any(|name| name == room), inside > 0, "step {step}");
        }
    }
}
