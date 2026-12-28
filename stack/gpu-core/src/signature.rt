//! A kernel's parameters as its PTX declares them. The driver takes each argument's size from there and can't tell
//! what the host gave it, so a wrong argument would be read as other bytes. `check` compares the two first.

/// What a parameter is declared as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Param {
    /// 8, 16, 32 or 64 bits of an integer or of no type.
    Bits(u32),
    F32,
    F64,
}

/// An argument of a launch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Arg {
    Bool(bool),
    U8(u8),
    I8(i8),
    U16(u16),
    I16(i16),
    U32(u32),
    I32(i32),
    U64(u64),
    I64(i64),
    F32(f32),
    F64(f64),
}

impl Arg {
    pub fn param(self) -> Param {
        match self {
            Arg::Bool(_) | Arg::U8(_) | Arg::I8(_) => Param::Bits(8),
            Arg::U16(_) | Arg::I16(_) => Param::Bits(16),
            Arg::U32(_) | Arg::I32(_) => Param::Bits(32),
            Arg::U64(_) | Arg::I64(_) => Param::Bits(64),
            Arg::F32(_) => Param::F32,
            Arg::F64(_) => Param::F64,
        }
    }

    /// The bytes that the driver copies, which are the first of these: the hosts of CUDA are little-endian.
    pub fn bytes(self) -> [u8; 8] {
        let bits = match self {
            Arg::Bool(a) => a as u64,
            Arg::U8(a) => a as u64,
            Arg::I8(a) => a as u64,
            Arg::U16(a) => a as u64,
            Arg::I16(a) => a as u64,
            Arg::U32(a) => a as u64,
            Arg::I32(a) => a as u64,
            Arg::U64(a) => a,
            Arg::I64(a) => a as u64,
            Arg::F32(a) => a.to_bits() as u64,
            Arg::F64(a) => a.to_bits(),
        };
        bits.to_le_bytes()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArgError {
    Count { declared: usize, given: usize },
    /// The first argument that differs, counted from 0.
    Type { at: usize, declared: Param },
}

impl std::fmt::Display for ArgError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ArgError::Count { declared, given } => {
                write!(f, "the kernel takes {declared} arguments, and {given} were given")
            }
            ArgError::Type { at, declared } => {
                write!(f, "argument {at} is declared as {declared:?}, and was given as something else")
            }
        }
    }
}

impl std::error::Error for ArgError {}

pub fn check(declared: &[Param], arguments: &[Arg]) -> Result<(), ArgError> {
    if declared.len() != arguments.len() {
        return Err(ArgError::Count { declared: declared.len(), given: arguments.len() });
    }
    for (at, (param, argument)) in declared.iter().zip(arguments).enumerate() {
        if argument.param() != *param {
            return Err(ArgError::Type { at, declared: *param });
        }
    }
    Ok(())
}

/// The parameters of the entry of this name, in order. `None` if the module has no such entry, or declares a
/// parameter that isn't one number, such as an array.
pub fn kernel_parameters(ptx: &str, kernel: &str) -> Option<Vec<Param>> {
    let text = without_comments(ptx);
    let mut rest = text.as_str();
    while let Some(at) = rest.find(".entry") {
        let before_ok = at == 0 || rest.as_bytes()[at - 1].is_ascii_whitespace();
        let after_kw = &rest[at + ".entry".len()..];
        let after_ok = after_kw.as_bytes().first().is_some_and(u8::is_ascii_whitespace);
        rest = after_kw;
        if !before_ok || !after_ok {
            continue;
        }
        rest = rest.trim_start();
        let name_end = rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '$'))?;
        if &rest[..name_end] != kernel {
            continue;
        }
        let after = rest[name_end..].trim_start();
        let Some(list) = after.strip_prefix('(') else {
            return Some(Vec::new());
        };
        let list = &list[..list.find(')')?];
        if list.trim().is_empty() {
            return Some(Vec::new());
        }
        return list.split(',').map(parameter).collect();
    }
    None
}

/// One `.param` with an optional `.align N` before the scalar type.
fn parameter(declaration: &str) -> Option<Param> {
    if declaration.contains('[') {
        return None;
    }
    let mut words = declaration.split_whitespace();
    if words.next()? != ".param" {
        return None;
    }
    let scalar = match words.next()? {
        ".align" => {
            let alignment = words.next()?.parse::<u32>().ok()?;
            if !alignment.is_power_of_two() {
                return None;
            }
            words.next()?
        }
        other => other,
    };
    Some(match scalar {
        ".b8" | ".u8" | ".s8" => Param::Bits(8),
        ".b16" | ".u16" | ".s16" => Param::Bits(16),
        ".b32" | ".u32" | ".s32" => Param::Bits(32),
        ".b64" | ".u64" | ".s64" => Param::Bits(64),
        ".f32" => Param::F32,
        ".f64" => Param::F64,
        _ => return None,
    })
}

/// Strip PTX C-style comments and double-quoted string literals.
fn without_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.char_indices().peekable();
    while let Some((_, c)) = chars.next() {
        if c == '/' {
            match chars.peek().map(|&(_, n)| n) {
                Some('/') => {
                    for (_, n) in chars.by_ref() {
                        if n == '\n' {
                            out.push('\n');
                            break;
                        }
                    }
                }
                Some('*') => {
                    chars.next();
                    while let Some((_, n)) = chars.next() {
                        if n == '*' && chars.peek().map(|&(_, m)| m) == Some('/') {
                            chars.next();
                            break;
                        }
                    }
                    out.push(' ');
                }
                _ => out.push('/'),
            }
        } else if c == '"' {
            out.push(' ');
            while let Some((_, n)) = chars.next() {
                if n == '\\' {
                    chars.next();
                } else if n == '"' {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}
