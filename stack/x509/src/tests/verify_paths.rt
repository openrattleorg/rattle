//! Path building: the certificates after the first may come in any order, and more than one may
//! be a possible issuer. The search tries the trust anchors first, then the others, and goes back
//! when a path fails.

use crate::verify::{ServerName, TrustAnchor, Verifier, VerifyError, MAX_CANDIDATES};
use super::verify::{anchor_of, ca, ca_exts, good_server_exts, key, pki, run, server, spki, Pki, NOW};
use super::*;
use std::time::Instant;

fn names(host: &str) -> ServerName<'_> {
    ServerName::dns(host).unwrap()
}

fn verify_with(anchors: &[TrustAnchor<'_>], denied: &[[u8; 32]], chain: &[Vec<u8>]) -> Result<crate::verify::Verified, VerifyError> {
    let refs: Vec<&[u8]> = chain.iter().map(|c| c.as_slice()).collect();
    Verifier::new(anchors, denied).verify_server(&refs, &names("example.com"), NOW)
}

#[test]
fn the_certificates_after_the_first_may_come_in_any_order() {
    // root - a - b - server, sent as server, a, b and every other order of a and b.
    let root = ca("Root", "Root", &key(1), &key(1), ca_exts(None));
    let a = ca("A", "Root", &key(2), &key(1), ca_exts(None));
    let b = ca("B", "A", &key(3), &key(2), ca_exts(None));
    let leaf = server("B", &key(3), good_server_exts());
    let anchors = [anchor_of(&root)];
    assert!(verify_with(&anchors, &[], &[leaf.clone(), b.clone(), a.clone()]).is_ok());
    assert!(verify_with(&anchors, &[], &[leaf.clone(), a.clone(), b.clone()]).is_ok());
    // A stranger in between, and the root sent as well, change nothing.
    let stranger = ca("Stranger", "Root", &key(4), &key(1), ca_exts(None));
    assert!(verify_with(&anchors, &[], &[leaf.clone(), stranger, a.clone(), root.clone(), b.clone()]).is_ok());
    // One that is missing is still missing.
    assert_eq!(verify_with(&anchors, &[], &[leaf, a]).unwrap_err(), VerifyError::UnknownIssuer);
}

#[test]
fn a_path_that_fails_does_not_stop_a_path_that_works() {
    let p = pki();
    // Two certificates "Inter": one that is not a CA, first, and the real one.
    let not_a_ca = ca("Inter", "Root", &key(2), &key(1), vec![san(&[&dns("inter.example")])]);
    let chain = vec![p.chain[0].clone(), not_a_ca.clone(), p.chain[1].clone()];
    assert!(run(&p.root, &chain, "example.com", NOW).is_ok());
    // One that is signed by a key of its own, and cannot have signed the server.
    let other = ca("Inter", "Root", &key(5), &key(1), ca_exts(Some(0)));
    let chain = vec![p.chain[0].clone(), other, p.chain[1].clone()];
    assert!(run(&p.root, &chain, "example.com", NOW).is_ok());
    // Both bad: the error is the one of the first.
    let chain = vec![p.chain[0].clone(), not_a_ca];
    assert_eq!(run(&p.root, &chain, "example.com", NOW).unwrap_err(), VerifyError::NotACa);
}

#[test]
fn a_cross_signed_ca_is_found_by_the_path_that_ends_at_an_anchor() {
    // Inter has the same name and key under two roots; only the second root is trusted.
    let old_root = ca("Old Root", "Old Root", &key(7), &key(7), ca_exts(None));
    let root = ca("Root", "Root", &key(1), &key(1), ca_exts(None));
    let under_old = ca("Inter", "Old Root", &key(2), &key(7), ca_exts(Some(0)));
    let under_new = ca("Inter", "Root", &key(2), &key(1), ca_exts(Some(0)));
    let leaf = server("Inter", &key(2), good_server_exts());
    let anchors = [anchor_of(&root)];
    assert!(verify_with(&anchors, &[], &[leaf.clone(), under_old.clone(), under_new.clone()]).is_ok());
    let both = [anchor_of(&old_root)];
    assert!(verify_with(&both, &[], &[leaf.clone(), under_new, under_old.clone()]).is_ok());
    assert_eq!(verify_with(&[], &[], &[leaf, under_old]).unwrap_err(), VerifyError::UnknownIssuer);
}

#[test]
fn the_trust_anchors_are_tried_before_the_other_certificates() {
    let p = pki();
    // The same CA as an anchor and, run out, in the chain: the anchor decides.
    let mut old = Parts::new();
    old.subject = name("Inter");
    old.issuer = name("Root");
    old.spki = spki(&key(2));
    old.validity = seq(&[&utc("200101000000Z"), &utc("210101000000Z")]);
    old.exts = Some(ca_exts(Some(0)));
    let expired_inter = super::verify::sign(&mut old, &key(1));
    let anchors = [anchor_of(&expired_inter)];
    assert!(verify_with(&anchors, &[], &[p.chain[0].clone(), p.chain[1].clone()]).is_ok());
}

#[test]
fn the_error_is_the_one_of_the_path_that_got_furthest() {
    let root = ca("Root", "Root", &key(1), &key(1), ca_exts(None));
    // Two certificates "Inter" for the server: one that stops at once, and one that goes on to an
    // expired CA above it.
    let stops = ca("Inter", "Root", &key(2), &key(1), vec![san(&[&dns("inter.example")])]);
    let mut old = Parts::new();
    old.subject = name("Top");
    old.issuer = name("Root");
    old.spki = spki(&key(3));
    old.validity = seq(&[&utc("200101000000Z"), &utc("210101000000Z")]);
    old.exts = Some(ca_exts(None));
    let top = super::verify::sign(&mut old, &key(1));
    let goes_on = ca("Inter", "Top", &key(2), &key(3), ca_exts(None));
    let leaf = server("Inter", &key(2), good_server_exts());
    let anchors = [anchor_of(&root)];
    let expired = VerifyError::Expired { by_seconds: 1_780_272_000 - 1_609_459_200 };
    assert_eq!(verify_with(&anchors, &[], &[leaf.clone(), stops.clone(), goes_on.clone(), top.clone()]).unwrap_err(), expired);
    assert_eq!(verify_with(&anchors, &[], &[leaf, goes_on, top, stops]).unwrap_err(), expired);
}

#[test]
fn a_key_on_the_list_of_denied_keys_is_refused_wherever_it_is_in_the_path() {
    let p = pki();
    let hash = |k: u8| crypto::sha256(&spki(&key(k)));
    let anchors = [anchor_of(&p.root)];
    assert!(verify_with(&anchors, &[], &p.chain).is_ok());
    assert!(verify_with(&anchors, &[hash(33)], &p.chain).is_ok());
    for (k, what) in [(9, "the server"), (2, "an intermediate"), (1, "the anchor")] {
        assert_eq!(verify_with(&anchors, &[hash(33), hash(k)], &p.chain).unwrap_err(), VerifyError::Distrusted, "{what}");
    }
    // A denied intermediate leaves a path that does not have it.
    let other = ca("Inter", "Root", &key(5), &key(1), ca_exts(Some(0)));
    let leaf = server("Inter", &key(5), good_server_exts());
    assert!(verify_with(&anchors, &[hash(2)], &[leaf, other, p.chain[1].clone()]).is_ok());
}

#[test]
fn a_ca_name_constraint_limits_the_names_below_it() {
    let root = ca("Root", "Root", &key(1), &key(1), ca_exts(None));
    let limited = |excluded: &str| {
        let mut exts = ca_exts(Some(0));
        exts.push(name_constraints_excluding(excluded));
        let inter = ca("Inter", "Root", &key(2), &key(1), exts);
        let leaf = server("Inter", &key(2), good_server_exts());
        verify_with(&[anchor_of(&root)], &[], &[leaf, inter])
    };
    assert!(limited("bad.example").is_ok());
    assert!(limited("other.com").is_ok());
    assert_eq!(limited("example.com").unwrap_err(), VerifyError::ConstraintViolated);
    assert_eq!(limited("com").unwrap_err(), VerifyError::ConstraintViolated);
    // Names above the CA, and the CA's own, are not limited by it: the root is an anchor and says nothing.
    let mut exts = ca_exts(None);
    exts.push(name_constraints_excluding("example.com"));
    let top = ca("Top", "Root", &key(3), &key(1), exts);
    let mid = ca("Mid", "Top", &key(2), &key(3), vec![basic_constraints(true, None), key_usage_cert_sign(), san(&[&dns("mid.example.com")])]);
    let leaf = server("Mid", &key(2), good_server_exts());
    let anchors = [anchor_of(&root)];
    assert_eq!(verify_with(&anchors, &[], &[leaf.clone(), mid.clone(), top.clone()]).unwrap_err(), VerifyError::ConstraintViolated);
    // The name of an intermediate that is self-issued is not checked, as RFC 5280 6.1.3 says: a CA that
    // changed its key signed its new certificate with the old key, and the server is signed with the new one.
    let mid_new = ca("Mid", "Mid", &key(4), &key(2), vec![basic_constraints(true, None), key_usage_cert_sign(), san(&[&dns("mid.example.com")])]);
    let mid_old = ca("Mid", "Top", &key(2), &key(3), ca_exts(None));
    let mut other_exts = ca_exts(None);
    other_exts.push(name_constraints_excluding("mid.example.com"));
    let top2 = ca("Top", "Root", &key(3), &key(1), other_exts);
    let leaf = server("Mid", &key(4), good_server_exts());
    assert!(verify_with(&anchors, &[], &[leaf, mid_new, mid_old, top2]).is_ok());
    let _ = (mid, top);
}

#[test]
fn a_critical_name_constraint_of_another_kind_fails_the_chain_whatever_the_names() {
    let root = ca("Root", "Root", &key(1), &key(1), ca_exts(None));
    let with = |critical: bool| {
        let email = seq(&[&tlv(0x81, b"corp.example")]);
        let nc = ext(crate::oid::NAME_CONSTRAINTS, critical, &seq(&[&tlv(0xA0, &email)]));
        let mut exts = ca_exts(Some(0));
        exts.push(nc);
        let inter = ca("Inter", "Root", &key(2), &key(1), exts);
        let leaf = server("Inter", &key(2), good_server_exts());
        verify_with(&[anchor_of(&root)], &[], &[leaf, inter]).map(|_| ())
    };
    assert_eq!(with(true), Err(VerifyError::UnsupportedConstraint));
    assert_eq!(with(false), Ok(()));
}

#[test]
fn the_candidates_that_are_tried_have_a_budget() {
    let root = ca("Root", "Root", &key(1), &key(1), ca_exts(None));
    let leaf = server("Inter", &key(2), good_server_exts());
    let anchors = [anchor_of(&root)];
    // MAX_CANDIDATES certificates "Inter" with another key, then the right one: the last is tried
    // after `MAX_CANDIDATES - 1` wrong ones, which is as many as are allowed.
    let wrong = |n: usize| -> Vec<Vec<u8>> { (0..n).map(|i| ca("Inter", "Root", &key(20 + i as u8), &key(1), ca_exts(Some(0)))).collect() };
    let good = ca("Inter", "Root", &key(2), &key(1), ca_exts(Some(0)));
    let build = |n: usize| {
        let mut chain = vec![leaf.clone()];
        chain.extend(wrong(n));
        chain.push(good.clone());
        chain
    };
    assert!(verify_with(&anchors, &[], &build(MAX_CANDIDATES - 1)).is_ok());
    assert_eq!(verify_with(&anchors, &[], &build(MAX_CANDIDATES)).unwrap_err(), VerifyError::TooMuchWork);
}

#[test]
fn a_grid_of_cross_signed_certificates_stops_at_its_budget() {
    // Six levels with three certificates each (same name and key, another serial number), the
    // top one signed by nobody that is trusted: 3^6 paths, all alike and all dead.
    let levels = 6;
    let variants = 3;
    let mut pool = Vec::new();
    for level in 1..=levels {
        for v in 0..variants {
            let mut parts = Parts::new();
            parts.subject = name(&format!("L{level}"));
            parts.issuer = name(&format!("L{}", level + 1));
            parts.spki = spki(&key(2));
            parts.serial = int(&[1, v as u8 + 1]);
            parts.exts = Some(ca_exts(None));
            pool.push(super::verify::sign(&mut parts, &key(2)));
        }
    }
    let root = ca("Nowhere", "Nowhere", &key(1), &key(1), ca_exts(None));
    let mut chain = vec![server("L1", &key(2), good_server_exts())];
    chain.extend(pool);
    let started = Instant::now();
    let answer = verify_with(&[anchor_of(&root)], &[], &chain);
    assert_eq!(answer.unwrap_err(), VerifyError::TooMuchWork);
    // About 30 ms on a quiet machine, without optimization. The bound is wide because the controls run many
    // copies of this at once; the budget is what stops the search, and the answer above shows it did.
    assert!(started.elapsed().as_secs_f64() < 5.0, "{:?}", started.elapsed());
}

#[test]
fn a_chain_of_seven_intermediates_stops_at_once() {
    let started = Instant::now();
    let Pki { root, chain } = super::verify::long_pki(7);
    assert_eq!(run(&root, &chain, "example.com", NOW).unwrap_err(), VerifyError::TooMuchWork);
    assert!(started.elapsed().as_secs_f64() < 5.0);
    let Pki { root, chain } = super::verify::long_pki(6);
    assert!(run(&root, &chain, "example.com", NOW).is_ok());
}

#[test]
fn a_root_that_is_sent_and_not_trusted_ends_the_path() {
    // The server sends its chain with the root, and the root is not one of ours.
    let root = ca("Root", "Root", &key(1), &key(1), ca_exts(None));
    let p = pki();
    let chain = vec![p.chain[0].clone(), p.chain[1].clone(), root];
    let other = ca("Other", "Other", &key(4), &key(4), ca_exts(None));
    assert_eq!(run(&other, &chain, "example.com", NOW).unwrap_err(), VerifyError::UnknownIssuer);
}

#[test]
fn a_server_may_send_so_many_certificates_and_no_more() {
    let p = pki();
    let junk = vec![0x30, 0x00];
    let with = |n: usize| {
        let mut chain = p.chain.clone();
        chain.extend(std::iter::repeat_n(junk.clone(), n - chain.len()));
        chain
    };
    assert_eq!(with(crate::verify::MAX_POOL + 1).len(), crate::verify::MAX_POOL + 1);
    assert!(run(&p.root, &with(crate::verify::MAX_POOL + 1), "example.com", NOW).is_ok());
    assert_eq!(run(&p.root, &with(crate::verify::MAX_POOL + 2), "example.com", NOW).unwrap_err(), VerifyError::TooMuchWork);
}

#[test]
fn the_signature_checks_of_a_path_count_with_those_of_the_anchors() {
    // Wrong anchors named "Inter", then the right path: leaf by Inter (pool), Inter by Root (anchor).
    // Each wrong anchor is a check, so is the one of the pool's Inter, so is the root's: 100 in all is allowed.
    let root = ca("Root", "Root", &key(1), &key(1), ca_exts(None));
    let p = pki();
    let impostors = |n: usize| -> Vec<Vec<u8>> { (0..n).map(|i| ca("Inter", "Inter", &key(30 + i as u8), &key(30 + i as u8), ca_exts(None))).collect() };
    let run_with = |n: usize| {
        let wrong = impostors(n);
        let mut anchors: Vec<TrustAnchor<'_>> = wrong.iter().map(|c| anchor_of(c)).collect();
        anchors.push(anchor_of(&root));
        verify_with(&anchors, &[], &p.chain)
    };
    assert!(run_with(crate::verify::MAX_SIGNATURE_CHECKS - 2).is_ok());
    assert_eq!(run_with(crate::verify::MAX_SIGNATURE_CHECKS - 1).unwrap_err(), VerifyError::TooMuchWork);
}

#[test]
fn the_name_comparisons_of_a_chain_have_a_budget() {
    let root = ca("Root", "Root", &key(1), &key(1), ca_exts(None));
    let subtrees = |n: usize| -> Vec<Vec<u8>> {
        let mut v: Vec<Vec<u8>> = (0..n - 1).map(|i| dns(&format!("s{i}.example"))).collect();
        v.push(dns("example.com"));
        v
    };
    let build = |permitted: usize, names: usize| {
        let items: Vec<Vec<u8>> = subtrees(permitted).iter().map(|b| seq(&[b])).collect();
        let refs: Vec<&[u8]> = items.iter().map(|i| i.as_slice()).collect();
        let nc = ext(crate::oid::NAME_CONSTRAINTS, true, &seq(&[&tlv(0xA0, &cat(&refs))]));
        let mut exts = ca_exts(Some(0));
        exts.push(nc);
        let inter = ca("Inter", "Root", &key(2), &key(1), exts);
        let hosts: Vec<Vec<u8>> = (0..names).map(|i| dns(&format!("h{i}.example.com"))).collect();
        let host_refs: Vec<&[u8]> = hosts.iter().map(|h| h.as_slice()).collect();
        let leaf = server("Inter", &key(2), vec![san(&host_refs), eku_server_auth()]);
        let name = ServerName::dns("h0.example.com").unwrap();
        let anchors = [anchor_of(&root)];
        // Another certificate of the same name and key, with no constraints: the budget is not a path that fails.
        let plain = ca("Inter", "Root", &key(2), &key(1), ca_exts(Some(0)));
        let refs: Vec<&[u8]> = [leaf.as_slice(), inter.as_slice(), plain.as_slice()].to_vec();
        Verifier::new(&anchors, &[]).verify_server(&refs, &name, NOW).map(|_| ())
    };
    assert_eq!(build(500, 500), Ok(()));
    // The second certificate would have done, and the answer is still that the work was too much.
    assert_eq!(build(500, 501), Err(VerifyError::TooMuchWork));
}

#[test]
fn a_ca_that_may_issue_for_one_name_cannot_issue_a_wildcard_that_covers_others() {
    let root = ca("Root", "Root", &key(1), &key(1), ca_exts(None));
    let permitted = |subtree: &str| {
        let nc = ext(crate::oid::NAME_CONSTRAINTS, true, &seq(&[&tlv(0xA0, &seq(&[&dns(subtree)]))]));
        let mut exts = ca_exts(Some(0));
        exts.push(nc);
        let inter = ca("Inter", "Root", &key(2), &key(1), exts);
        let leaf = server("Inter", &key(2), vec![san(&[&dns("*.example.com")]), eku_server_auth()]);
        let anchors = [anchor_of(&root)];
        let refs: Vec<&[u8]> = vec![leaf.as_slice(), inter.as_slice()];
        let name = ServerName::dns("evil.example.com").unwrap();
        Verifier::new(&anchors, &[]).verify_server(&refs, &name, NOW).map(|_| ())
    };
    assert_eq!(permitted("x.example.com"), Err(VerifyError::ConstraintViolated));
    assert_eq!(permitted("X.Example.com"), Err(VerifyError::ConstraintViolated));
    assert_eq!(permitted("example.com"), Ok(()));
    assert_eq!(permitted(".example.com"), Ok(()));
}

/// A root with the name constraint `limit` (a `[0]` or `[1]` element), and a chain below it.
fn under_a_root_with(limit: Vec<u8>, critical: bool) -> Result<(), VerifyError> {
    let mut exts = ca_exts(None);
    exts.push(ext(crate::oid::NAME_CONSTRAINTS, critical, &seq(&[&limit])));
    let root = ca("Root", "Root", &key(1), &key(1), exts);
    let leaf = server("Inter", &key(2), good_server_exts());
    let inter = ca("Inter", "Root", &key(2), &key(1), ca_exts(Some(0)));
    let anchors = [anchor_of(&root)];
    verify_with(&anchors, &[], &[leaf, inter]).map(|_| ())
}

#[test]
fn the_name_constraints_of_a_trust_anchor_are_applied() {
    let excluded = |name: &str| tlv(0xA1, &seq(&[&dns(name)]));
    let permitted = |name: &str| tlv(0xA0, &seq(&[&dns(name)]));
    assert_eq!(under_a_root_with(excluded("example.com"), true), Err(VerifyError::ConstraintViolated));
    assert_eq!(under_a_root_with(excluded("other.com"), true), Ok(()));
    assert_eq!(under_a_root_with(permitted("other.com"), true), Err(VerifyError::ConstraintViolated));
    assert_eq!(under_a_root_with(permitted("example.com"), true), Ok(()));
    // The constraints of a root are applied to the CAs below it as well, not only to the server.
    let root_nc = ext(crate::oid::NAME_CONSTRAINTS, true, &seq(&[&excluded("inter.example")]));
    let mut exts = ca_exts(None);
    exts.push(root_nc);
    let root = ca("Root", "Root", &key(1), &key(1), exts);
    let inter = ca("Inter", "Root", &key(2), &key(1), vec![basic_constraints(true, Some(1)), key_usage_cert_sign(), san(&[&dns("inter.example")])]);
    let mid = ca("Mid", "Inter", &key(3), &key(2), ca_exts(None));
    let leaf = server("Mid", &key(3), good_server_exts());
    assert_eq!(verify_with(&[anchor_of(&root)], &[], &[leaf, mid, inter]).unwrap_err(), VerifyError::ConstraintViolated);
    // A root's constraint of another kind is always taken as critical.
    let email = tlv(0xA1, &seq(&[&tlv(0x81, b"corp.example")]));
    assert_eq!(under_a_root_with(email.clone(), false), Err(VerifyError::UnsupportedConstraint));
    // A root that has no constraints, and the anchor made by hand with none, limit nothing.
    let root = ca("Root", "Root", &key(1), &key(1), ca_exts(None));
    let by_hand = [TrustAnchor { name_constraints: None, ..anchor_of(&root) }];
    let p = pki();
    assert!(verify_with(&by_hand, &[], &p.chain).is_ok());
    let _ = email;
}

#[test]
fn a_trust_anchor_that_keeps_its_constraints_is_found_when_a_first_one_fails() {
    // Two roots of the same name and key, one with constraints that refuse the server, one without:
    // the second one is tried and the chain is good.
    let mut exts = ca_exts(None);
    exts.push(name_constraints_excluding("example.com"));
    let limited = ca("Root", "Root", &key(1), &key(1), exts);
    let open = ca("Root", "Root", &key(1), &key(1), ca_exts(None));
    let p = pki();
    let anchors = [anchor_of(&limited), anchor_of(&open)];
    assert!(verify_with(&anchors, &[], &p.chain).is_ok());
    assert_eq!(verify_with(&anchors[..1], &[], &p.chain).unwrap_err(), VerifyError::ConstraintViolated);
}

#[test]
fn a_server_certificate_that_says_it_is_a_ca_is_refused() {
    let root = ca("Root", "Root", &key(1), &key(1), ca_exts(None));
    let anchors = [anchor_of(&root)];
    let make = |exts: Vec<Vec<u8>>| verify_with(&anchors, &[], &[server("Root", &key(1), exts)]).map(|_| ());
    let mut good = good_server_exts();
    assert_eq!(make(good.clone()), Ok(()));
    good.push(basic_constraints(true, None));
    assert_eq!(make(good.clone()), Err(VerifyError::WrongUsage));
    // `cA FALSE` (an empty `basicConstraints`) is what a server's certificate says.
    let mut plain = good_server_exts();
    plain.push(basic_constraints(false, None));
    assert_eq!(make(plain), Ok(()));
}

#[test]
fn the_budget_that_runs_out_in_a_trust_anchor_ends_the_call() {
    // The first root has 1,024 subtrees, the server 1,024 names, and every name matches the last subtree: that is
    // more comparisons than the budget. The second root, of the same name and key, has none and would do;
    // it is not tried, as no other path is after a budget is used up.
    let mut subtrees: Vec<Vec<u8>> = (0..1023).map(|i| seq(&[&dns(&format!("s{i}.example"))])).collect();
    subtrees.push(seq(&[&dns("example.com")]));
    let refs: Vec<&[u8]> = subtrees.iter().map(|s| s.as_slice()).collect();
    let mut exts = ca_exts(None);
    exts.push(ext(crate::oid::NAME_CONSTRAINTS, true, &seq(&[&tlv(0xA0, &cat(&refs))])));
    let heavy = ca("Root", "Root", &key(1), &key(1), exts);
    let open = ca("Root", "Root", &key(1), &key(1), ca_exts(None));
    let hosts: Vec<Vec<u8>> = (0..1024).map(|i| dns(&format!("h{i}.example.com"))).collect();
    let host_refs: Vec<&[u8]> = hosts.iter().map(|h| h.as_slice()).collect();
    let leaf = server("Root", &key(1), vec![san(&host_refs), eku_server_auth()]);
    let name = ServerName::dns("h0.example.com").unwrap();
    let anchors = [anchor_of(&heavy), anchor_of(&open)];
    let chain: Vec<&[u8]> = vec![leaf.as_slice()];
    assert_eq!(Verifier::new(&anchors, &[]).verify_server(&chain, &name, NOW).map(|_| ()), Err(VerifyError::TooMuchWork));
    assert_eq!(Verifier::new(&anchors[1..], &[]).verify_server(&chain, &name, NOW).map(|_| ()), Ok(()));
}
