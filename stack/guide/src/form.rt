//! Reads the body of an HTML form: `application/x-www-form-urlencoded`
//! (WHATWG URL Standard, section 5.1). Pure: bytes in, fields out.

use http::form::{self, Refused};

/// The most fields one form may have.
pub const MAX_FIELDS: usize = 20;

/// The fields of a form body, in the order sent. `a=1&b=x+y%21` is
/// `[("a", "1"), ("b", "x y!")]`. A `+` is a space, `%XX` is a byte, and a
/// field with no `=` has an empty value. Empty pieces (`a=1&&b=2`) are
/// skipped. A body that is not UTF-8, has a bad `%XX` or has more than
/// `MAX_FIELDS` fields is not a form.
pub fn parse(body: &[u8]) -> Result<Vec<(String, String)>, &'static str> {
    form::parse_limited(body, MAX_FIELDS).map_err(|why| match why {
        Refused::NotUtf8 => "the form is not UTF-8",
        Refused::BadEscape => "the form has a bad %-escape",
        Refused::TooManyFields => "the form has too many fields",
    })
}

/// The first field called `name`.
pub fn get<'a>(fields: &'a [(String, String)], name: &str) -> Option<&'a str> {
    form::get(fields, name)
}
