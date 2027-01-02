//! The roots to trust, from the text of a PEM file: what libpq reads from `sslrootcert`. No I/O: the caller reads
//! the file and passes the text, so a test needs no file.

use x509::trust::Roots;

/// Every `CERTIFICATE` block of `text` becomes a root. Other blocks are skipped. A text with no certificate in
/// it, a block that is not a certificate and more than `x509::trust::MAX_ROOTS` of them are errors; the text of
/// the error says which, and is fit to show to the person who named the file.
pub fn from_pem(text: &str) -> Result<Roots, String> {
    let blocks = tls::pem::certificates(text).map_err(|why| format!("no certificate could be read from it ({why})"))?;
    let mut roots = Roots::new();
    for der in &blocks {
        roots.add_der(der).map_err(|why| format!("a certificate in it cannot be used ({why})"))?;
    }
    Ok(roots)
}
