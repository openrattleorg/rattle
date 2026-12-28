//! The languages that the browser's user reads.
//!
//! Owns the list that `ui.js` hands over before the app starts, and again
//! each time the user changes it. Never absorbs the choice between them:
//! `ui::i18n::Catalog::choose` picks the locale.

use std::cell::RefCell;

thread_local! {
    static LIST: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// The user's languages, the best first, as `navigator.languages` has them:
/// `["pl-PL", "en"]`. Empty outside a browser, and on a page that has none.
///
/// The list is there before `ui_start` runs, so the first frame can be in the
/// right language. When the user changes it later, the app's root element gets
/// a `languagechange` event, and this gives the new list by then.
pub fn languages() -> Vec<String> {
    LIST.with_borrow(|bytes| {
        let list = std::str::from_utf8(bytes).unwrap_or("");
        list.lines().filter(|name| !name.is_empty()).map(str::to_owned).collect()
    })
}

// The host writes exactly len bytes, one language per line, before its next
// call. Like ui_seed, this is available before there is a running app.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn ui_languages(len: usize) -> *mut u8 {
    LIST.with_borrow_mut(|bytes| {
        bytes.clear();
        bytes.resize(len, 0);
        bytes.as_mut_ptr()
    })
}

pub(crate) fn clear() {
    LIST.take();
}

#[cfg(test)]
pub(crate) fn hand_over(list: &[u8]) {
    ui_languages(list.len());
    LIST.with_borrow_mut(|bytes| bytes.copy_from_slice(list));
}
