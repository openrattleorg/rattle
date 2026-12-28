//! Parameters. A value becomes the text that goes in `Bind`, or NULL. It is
//! never put into the SQL: write `$1`, `$2`, ... in the SQL and pass the
//! values beside it. The server guesses a parameter's type from where it is
//! used, and takes plain text when it cannot; a bare `NULL` has no type to
//! guess, so write `$1::int` there.

/// A Rust value that has a text form for the server.
pub trait ToParam {
    /// The text, or `None` for SQL NULL.
    fn to_param(&self) -> Option<String>;
}

impl ToParam for str {
    fn to_param(&self) -> Option<String> {
        Some(self.to_string())
    }
}

impl ToParam for String {
    fn to_param(&self) -> Option<String> {
        Some(self.clone())
    }
}

impl ToParam for bool {
    fn to_param(&self) -> Option<String> {
        Some(if *self { "t" } else { "f" }.to_string())
    }
}

macro_rules! integers {
    ($($t:ty)*) => {$(
        impl ToParam for $t {
            fn to_param(&self) -> Option<String> {
                Some(self.to_string())
            }
        }
    )*};
}
integers!(i8 i16 i32 i64 u8 u16 u32 u64);

// A reference to a sized value, and the two unsized ones that a caller passes: `&str` and `&dyn ToParam`.
// They are written out, since the Rattle compiler cannot use `impl<T: ?Sized> ToParam for &T` with `T = str`
// (a type parameter there is never `str`, a slice or a `dyn`), so `&"x"` would not be a parameter.
impl<T: ToParam> ToParam for &T {
    fn to_param(&self) -> Option<String> {
        (**self).to_param()
    }
}

impl ToParam for &str {
    fn to_param(&self) -> Option<String> {
        (**self).to_param()
    }
}

impl ToParam for &dyn ToParam {
    fn to_param(&self) -> Option<String> {
        (**self).to_param()
    }
}

/// `None` is NULL.
impl<T: ToParam> ToParam for Option<T> {
    fn to_param(&self) -> Option<String> {
        self.as_ref().and_then(ToParam::to_param)
    }
}
