//! A service shared access signature that lets its holder read one blob
//! until a given time, as Microsoft's "Create a service SAS" page says for
//! version 2020-12-06 and later.

use crate::{Key, VERSION};

/// The string that is signed: sixteen fields, of which this link sets the
/// permission, the end, the resource, the protocol, the version and the kind.
pub fn string_to_sign(account: &str, container: &str, blob: &str, expiry: &str, protocol: &str) -> String {
    let resource = format!("/blob/{account}/{container}/{blob}");
    // Permission, start, expiry, resource, stored policy, addresses,
    // protocol, version, kind, snapshot, encryption scope, and five headers
    // of the answer.
    ["r", "", expiry, &resource, "", "", protocol, VERSION, "b", "", "", "", "", "", "", ""].join("\n")
}

/// The query of the link. `protocol` is "https", or "" for either.
pub fn query(key: &Key, account: &str, container: &str, blob: &str, expiry: &str, protocol: &str) -> String {
    let signature = key.sign(&string_to_sign(account, container, blob, expiry, protocol));
    let protocol = if protocol.is_empty() { String::new() } else { format!("&spr={protocol}") };
    format!(
        "sv={VERSION}&se={}&sr=b&sp=r{protocol}&sig={}",
        crate::store::encode(expiry, false),
        crate::store::encode(&signature, false)
    )
}
