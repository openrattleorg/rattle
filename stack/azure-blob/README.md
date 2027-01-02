# azure-blob

A client for Azure Blob Storage on [`crypto`](../crypto/README.md) and [`client`](../client/README.md). Tracking: [#70](https://github.com/openrattleorg/rattle/issues/70).

```rust
use azure_blob::{Config, Key, Store};
use client::{Options, Roots};

let mut roots = Roots::new();
let bundle = std::fs::read_to_string("/etc/ssl/certs/ca-certificates.crt")?;
for certificate in tls::pem::certificates(&bundle).map_err(|_| "not PEM")? {
    let _ = roots.add_der(&certificate); // a system's bundle also holds kinds that are not implemented
}
let config = Config {
    endpoint: "https://myaccount.blob.core.windows.net".to_string(), // the account's BlobEndpoint
    account: "myaccount".to_string(),
    key: Key::from_base64(&std::env::var("AZURE_STORAGE_KEY")?).ok_or("not a key")?,
    container: "photos".to_string(),
};
let options = Options { tls: Some(std::sync::Arc::new(roots)), ..Options::default() };
let store = Store::with_options(config, options)?;
let now = i64::try_from(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs())?;
store.put("cats/a.jpg", &bytes, "image/jpeg", now)?;
let back = store.get("cats/a.jpg", now)?;
let link = store.link("cats/a.jpg", now, 600)?; // readable for ten minutes, without the key
```

| What | How |
|---|---|
| `get`, `put`, `head`, `delete` | One block blob of at most 10 MiB, signed with the account's Shared Key |
| `link` | A service shared access signature that reads one blob, for 1 second to 7 days |
| Errors | The status and Azure's code, such as `BlobNotFound`. The key is never printed |
| Names | A container name that Azure wouldn't take, and a blob name with a control character or an empty, `.` or `..` segment, are refused before anything is sent |

**The endpoint is `https://`**, reached over TLS 1.3 by `client`, with the certificate checked against the roots in `Options.tls`; without them no request is sent. `http://` is taken for a loopback host only (`localhost`, `127.0.0.0/8`, `[::1]`), for the Azurite emulator on the same machine. A link for an `https://` endpoint needs no request, and no roots, and allows HTTPS only.

No listing, no large uploads in blocks, no leases, snapshots or Microsoft Entra ID.

## Run the tests

```sh
stack/test.sh azure-blob
```

The strings to sign are compared with the examples of Microsoft's [Authorize with Shared Key](https://learn.microsoft.com/en-us/rest/api/storageservices/authorize-with-shared-key) page. That page gives no key, so the signatures in the tests were computed by a second implementation of its rules and of the [service SAS](https://learn.microsoft.com/en-us/rest/api/storageservices/create-service-sas) page's. In the tests the operations run against a fake server. Its author's run by hand against the Azurite 3.38.0 emulator, with names in several scripts, empty blobs and links, ran without a failure; **nothing here has talked to Azure itself.**
