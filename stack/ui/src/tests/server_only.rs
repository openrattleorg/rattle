use crate::{on_server, server_only};

server_only! {
    const WORD: &str = "server";

    fn word() -> &'static str {
        WORD
    }
}

#[test]
fn a_crates_own_tests_see_its_server_code() {
    assert_eq!(on_server!(word().len()), Some(6));
}
