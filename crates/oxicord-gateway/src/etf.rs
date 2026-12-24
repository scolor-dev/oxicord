//! Conversion between ETF (Erlang's External Term Format) and JSON. Used with `encoding=etf`.
//!
//! # Responsibilities
//! - Turns ETF received from Discord into a JSON string ([`to_json`]). From there it is read through the same
//!   path as JSON (`serde_json` and the oxicord-model types).
//! - Turns payloads we send (`serde_json` values) into ETF ([`from_json`]).
//!
//! # Out of scope
//! - Reading and writing terms Discord does not use (pid, port, reference, fun, bit strings, etc.). Unreadable terms
//!   are errors.
//! - Compressed terms (`term_to_binary(.., [compressed])`, tag 80). They appear neither in Discord's description nor in erlpack,
//!   so they are not read (an error). We never send them either (the official docs say they cannot be sent).
//!
//! # Behavior
//! Receiving (ETF → JSON):
//! - Integers become JSON numbers as is. However, those whose absolute value exceeds 2^53 - 1 (snowflake IDs and
//!   permission bits) become JSON strings. In Discord's JSON such values always arrive as strings,
//!   so the shape matches what is received as JSON (and no digits are lost when read from JavaScript, etc.).
//!   The official docs say snowflakes arrive as "a 64-bit integer or a string", and oxicord-model's ID types
//!   read both. Snowflakes at or below 2^53 (which do not occur in practice) stay numbers, and those are readable too.
//! - The atoms `nil` and `null` become null, `true` / `false` become booleans, and other atoms become strings
//!   (the same as erlpack, which Discord gives as an example).
//! - Binaries become strings (an error if not UTF-8).
//! - Lists and tuples become arrays. `STRING_EXT` (a list of only small integers packed by Erlang) also
//!   becomes an array of integers (the same as erlpack; Discord's strings arrive as binaries).
//! - Maps become objects. Atom, binary, and integer keys become strings.
//! - Floating-point numbers become numbers (`NaN` and infinities cannot be JSON, so they are errors).
//!
//! Sending (JSON → ETF, in the same shape as erlpack):
//! - Objects become maps with binary keys (the official docs say "use string keys; atom keys get the connection
//!   closed with 4002").
//! - null becomes the atom `nil`, booleans the atoms `true` / `false`, and strings binaries.
//! - Integers become `SMALL_INTEGER_EXT` for 0 to 255, `INTEGER_EXT` if they fit in 32 bits, and
//!   `SMALL_BIG_EXT` if larger. Floating-point numbers become `NEW_FLOAT_EXT`.
//! - Arrays become lists (`NIL_EXT` if empty).
//! - Snowflake IDs are serialized as strings by oxicord-model, so they are sent as binaries (the official docs allow strings).
//!
//! # Limits
//! To keep broken or malicious data from exhausting memory or the stack, exceeding the following is an error.
//! - Nesting depth: [`MAX_DEPTH`] (the same depth at which `serde_json` can read JSON).
//! - Size of the JSON built: [`MAX_PAYLOAD`] (64 MiB, the same as the limit after decompression).
//! - Length values are compared against the remaining bytes before reading. Memory is never allocated up front by trusting a length.

use std::fmt::Write as _;

use serde_json::Value;

use crate::compression::MAX_PAYLOAD;

/// The nesting depth limit. The same as the depth at which `serde_json` can read JSON (127 levels of arrays and objects)
/// (deeper JSON could not be read anyway).
pub(crate) const MAX_DEPTH: usize = 127;

/// The range of integers that can stay JSON numbers (JavaScript's `Number.MAX_SAFE_INTEGER`).
const MAX_SAFE_INTEGER: u64 = (1 << 53) - 1;

/// The ETF version. Every term starts with this byte.
const VERSION: u8 = 131;

mod tag {
    pub const NEW_FLOAT: u8 = 70;
    pub const COMPRESSED: u8 = 80;
    pub const SMALL_INTEGER: u8 = 97;
    pub const INTEGER: u8 = 98;
    pub const FLOAT: u8 = 99;
    pub const ATOM: u8 = 100;
    pub const SMALL_TUPLE: u8 = 104;
    pub const LARGE_TUPLE: u8 = 105;
    pub const NIL: u8 = 106;
    pub const STRING: u8 = 107;
    pub const LIST: u8 = 108;
    pub const BINARY: u8 = 109;
    pub const SMALL_BIG: u8 = 110;
    pub const LARGE_BIG: u8 = 111;
    pub const SMALL_ATOM: u8 = 115;
    pub const MAP: u8 = 116;
    pub const ATOM_UTF8: u8 = 118;
    pub const SMALL_ATOM_UTF8: u8 = 119;
}

/// ETF could not be read or built.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub(crate) enum EtfError {
    #[error("ETF data does not start with version {VERSION}")]
    Version,
    #[error("ETF data ended unexpectedly")]
    Eof,
    #[error("ETF data has {0} trailing bytes")]
    Trailing(usize),
    #[error("unsupported ETF term (tag {0})")]
    Unsupported(u8),
    #[error("ETF term is nested deeper than {MAX_DEPTH}")]
    TooDeep,
    #[error("ETF payload exceeds {MAX_PAYLOAD} bytes as JSON")]
    TooLarge,
    #[error("ETF string is not UTF-8")]
    Utf8,
    #[error("ETF integer does not fit in 64 bits")]
    BigInteger,
    #[error("ETF float is not finite")]
    Float,
    #[error("ETF list is improper")]
    ImproperList,
    #[error("ETF map key is not an atom, binary or integer")]
    MapKey,
}

/// Turns one ETF payload into a JSON string.
pub(crate) fn to_json(data: &[u8]) -> Result<String, EtfError> {
    to_json_with_limit(data, MAX_PAYLOAD)
}

/// A variant of [`to_json`] whose size limit for the built JSON can be changed (so tests can make the limit small).
fn to_json_with_limit(data: &[u8], limit: usize) -> Result<String, EtfError> {
    let mut reader = Reader {
        data,
        pos: 0,
        out: String::with_capacity(data.len().min(limit)),
        limit,
    };
    if reader.u8()? != VERSION {
        return Err(EtfError::Version);
    }
    reader.term(0)?;
    match data.len() - reader.pos {
        0 => Ok(reader.out),
        n => Err(EtfError::Trailing(n)),
    }
}

/// The state while reading. JSON is appended as it reads.
struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
    out: String,
    /// The size limit of the JSON built.
    limit: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], EtfError> {
        // Do not trust the length; compare it with the remaining bytes
        let end = self.pos.checked_add(n).ok_or(EtfError::Eof)?;
        let bytes = self.data.get(self.pos..end).ok_or(EtfError::Eof)?;
        self.pos = end;
        Ok(bytes)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], EtfError> {
        Ok(self.take(N)?.try_into().expect("took exactly N bytes"))
    }

    fn u8(&mut self) -> Result<u8, EtfError> {
        Ok(self.array::<1>()?[0])
    }

    fn u16(&mut self) -> Result<usize, EtfError> {
        Ok(usize::from(u16::from_be_bytes(self.array()?)))
    }

    fn u32(&mut self) -> Result<usize, EtfError> {
        usize::try_from(u32::from_be_bytes(self.array()?)).map_err(|_| EtfError::TooLarge)
    }

    /// Appends JSON. An error if it would exceed the limit.
    fn push(&mut self, s: &str) -> Result<(), EtfError> {
        if self.out.len() + s.len() > self.limit {
            return Err(EtfError::TooLarge);
        }
        self.out.push_str(s);
        Ok(())
    }

    /// Writes an integer. Sizes that lose digits in JavaScript become strings (the same shape as Discord's JSON).
    fn integer(&mut self, negative: bool, magnitude: u64) -> Result<(), EtfError> {
        let mut text = String::with_capacity(24);
        let quoted = magnitude > MAX_SAFE_INTEGER;
        if quoted {
            text.push('"');
        }
        if negative && magnitude != 0 {
            text.push('-');
        }
        write!(text, "{magnitude}").expect("writing to a string does not fail");
        if quoted {
            text.push('"');
        }
        self.push(&text)
    }

    fn float(&mut self, value: f64) -> Result<(), EtfError> {
        if !value.is_finite() {
            return Err(EtfError::Float);
        }
        let text = serde_json::to_string(&value).map_err(|_| EtfError::Float)?;
        self.push(&text)
    }

    /// Writes a JSON string. The resulting size is counted first to check that it does not exceed the limit.
    fn string(&mut self, s: &str) -> Result<(), EtfError> {
        let escaped: usize = s.chars().map(escaped_len).sum::<usize>() + 2;
        if self.out.len() + escaped > self.limit {
            return Err(EtfError::TooLarge);
        }
        self.out.push('"');
        for c in s.chars() {
            match c {
                '"' => self.out.push_str("\\\""),
                '\\' => self.out.push_str("\\\\"),
                '\n' => self.out.push_str("\\n"),
                '\r' => self.out.push_str("\\r"),
                '\t' => self.out.push_str("\\t"),
                c if c < ' ' => {
                    write!(self.out, "\\u{:04x}", u32::from(c))
                        .expect("writing to a string does not fail");
                }
                c => self.out.push(c),
            }
        }
        self.out.push('"');
        Ok(())
    }

    fn utf8(&mut self, len: usize) -> Result<&'a str, EtfError> {
        let bytes = self.take(len)?;
        std::str::from_utf8(bytes).map_err(|_| EtfError::Utf8)
    }

    /// Reads a latin-1 atom (`ATOM_EXT` / `SMALL_ATOM_EXT`).
    fn latin1(&mut self, len: usize) -> Result<String, EtfError> {
        Ok(self.take(len)?.iter().map(|&b| char::from(b)).collect())
    }

    /// Reads an atom name. Returns `None` (without advancing) if it is not an atom.
    fn atom_name(&mut self, tag: u8) -> Result<Option<String>, EtfError> {
        Ok(Some(match tag {
            tag::ATOM => {
                let len = self.u16()?;
                self.latin1(len)?
            }
            tag::SMALL_ATOM => {
                let len = usize::from(self.u8()?);
                self.latin1(len)?
            }
            tag::ATOM_UTF8 => {
                let len = self.u16()?;
                self.utf8(len)?.to_owned()
            }
            tag::SMALL_ATOM_UTF8 => {
                let len = usize::from(self.u8()?);
                self.utf8(len)?.to_owned()
            }
            _ => return Ok(None),
        }))
    }

    /// Reads a big integer (`SMALL_BIG_EXT` / `LARGE_BIG_EXT`). An error if it does not fit in 64 bits.
    fn big(&mut self, len: usize) -> Result<(bool, u64), EtfError> {
        let negative = self.u8()? != 0;
        let digits = self.take(len)?;
        // Digits go from the lowest. Everything above the 8th byte must be 0
        let (low, high) = digits.split_at(digits.len().min(8));
        if high.iter().any(|&b| b != 0) {
            return Err(EtfError::BigInteger);
        }
        let mut bytes = [0u8; 8];
        bytes[..low.len()].copy_from_slice(low);
        let magnitude = u64::from_le_bytes(bytes);
        // Negative numbers only if they fit in an i64 (no Discord value is smaller than this)
        if negative && magnitude > 1 << 63 {
            return Err(EtfError::BigInteger);
        }
        Ok((negative, magnitude))
    }

    /// Reads one term and writes it as a JSON value.
    fn term(&mut self, depth: usize) -> Result<(), EtfError> {
        if depth >= MAX_DEPTH {
            return Err(EtfError::TooDeep);
        }
        let tag = self.u8()?;
        if let Some(name) = self.atom_name(tag)? {
            return match name.as_str() {
                "nil" | "null" => self.push("null"),
                "true" => self.push("true"),
                "false" => self.push("false"),
                _ => self.string(&name),
            };
        }
        match tag {
            tag::SMALL_INTEGER => {
                let n = self.u8()?;
                self.integer(false, u64::from(n))
            }
            tag::INTEGER => {
                let n = i32::from_be_bytes(self.array()?);
                self.integer(n < 0, u64::from(n.unsigned_abs()))
            }
            tag::SMALL_BIG => {
                let len = usize::from(self.u8()?);
                let (negative, magnitude) = self.big(len)?;
                self.integer(negative, magnitude)
            }
            tag::LARGE_BIG => {
                let len = self.u32()?;
                let (negative, magnitude) = self.big(len)?;
                self.integer(negative, magnitude)
            }
            tag::NEW_FLOAT => {
                let value = f64::from_be_bytes(self.array()?);
                self.float(value)
            }
            tag::FLOAT => {
                // The old form. A 31-byte string (padded with NUL at the end)
                let raw = self.take(31)?;
                let text = std::str::from_utf8(raw).map_err(|_| EtfError::Float)?;
                let value: f64 = text
                    .trim_end_matches('\0')
                    .trim()
                    .parse()
                    .map_err(|_| EtfError::Float)?;
                self.float(value)
            }
            tag::BINARY => {
                let len = self.u32()?;
                let s = self.utf8(len)?;
                self.string(s)
            }
            tag::NIL => self.push("[]"),
            tag::STRING => {
                let len = self.u16()?;
                let bytes = self.take(len)?;
                self.push("[")?;
                for (i, b) in bytes.iter().enumerate() {
                    if i > 0 {
                        self.push(",")?;
                    }
                    self.integer(false, u64::from(*b))?;
                }
                self.push("]")
            }
            tag::LIST => {
                let len = self.u32()?;
                self.sequence(len, depth)?;
                // The tail should be the empty list ([]). Anything else (an improper list) cannot be JSON
                if self.u8()? != tag::NIL {
                    return Err(EtfError::ImproperList);
                }
                Ok(())
            }
            tag::SMALL_TUPLE => {
                let len = usize::from(self.u8()?);
                self.sequence(len, depth)
            }
            tag::LARGE_TUPLE => {
                let len = self.u32()?;
                self.sequence(len, depth)
            }
            tag::MAP => {
                let len = self.u32()?;
                self.push("{")?;
                // Do not trust the count. If the data runs out, Eof occurs midway
                for i in 0..len {
                    if i > 0 {
                        self.push(",")?;
                    }
                    self.key()?;
                    self.push(":")?;
                    self.term(depth + 1)?;
                }
                self.push("}")
            }
            // Discord does not use compressed terms, so they are not read (they would also add decompression bomb concerns)
            tag::COMPRESSED => Err(EtfError::Unsupported(tag::COMPRESSED)),
            other => Err(EtfError::Unsupported(other)),
        }
    }

    /// Reads `len` elements and writes them as a JSON array.
    fn sequence(&mut self, len: usize, depth: usize) -> Result<(), EtfError> {
        self.push("[")?;
        for i in 0..len {
            if i > 0 {
                self.push(",")?;
            }
            self.term(depth + 1)?;
        }
        self.push("]")
    }

    /// Reads a map key and writes it as a JSON key (a string).
    fn key(&mut self) -> Result<(), EtfError> {
        let tag = self.u8()?;
        if let Some(name) = self.atom_name(tag)? {
            return self.string(&name);
        }
        match tag {
            tag::BINARY => {
                let len = self.u32()?;
                let s = self.utf8(len)?;
                self.string(s)
            }
            tag::SMALL_INTEGER => {
                let n = self.u8()?;
                self.string(&n.to_string())
            }
            tag::INTEGER => {
                let n = i32::from_be_bytes(self.array()?);
                self.string(&n.to_string())
            }
            // Big integers are read in both forms, the same as for values
            tag::SMALL_BIG => {
                let len = usize::from(self.u8()?);
                self.big_key(len)
            }
            tag::LARGE_BIG => {
                let len = self.u32()?;
                self.big_key(len)
            }
            _ => Err(EtfError::MapKey),
        }
    }

    /// Reads a big integer key and writes it as a JSON key (a string).
    fn big_key(&mut self, len: usize) -> Result<(), EtfError> {
        let (negative, magnitude) = self.big(len)?;
        let sign = if negative && magnitude != 0 { "-" } else { "" };
        self.string(&format!("{sign}{magnitude}"))
    }
}

/// The size (in bytes) of one character when written in a JSON string.
fn escaped_len(c: char) -> usize {
    match c {
        '"' | '\\' | '\n' | '\r' | '\t' => 2,
        c if c < ' ' => 6,
        c => c.len_utf8(),
    }
}

/// Turns a `serde_json` value into ETF (including the leading version byte).
///
/// Only payloads we build are sent, so nesting is shallow, but lengths exceeding 32 bits cannot be
/// represented in ETF and are errors.
pub(crate) fn from_json(value: &Value) -> Result<Vec<u8>, EtfError> {
    let mut out = vec![VERSION];
    write_term(&mut out, value, 0)?;
    Ok(out)
}

fn write_len(out: &mut Vec<u8>, len: usize) -> Result<(), EtfError> {
    let len = u32::try_from(len).map_err(|_| EtfError::TooLarge)?;
    out.extend_from_slice(&len.to_be_bytes());
    Ok(())
}

/// Writes an atom (`SMALL_ATOM_EXT`, the same as erlpack). Names are short ASCII only.
fn write_atom(out: &mut Vec<u8>, name: &str) {
    debug_assert!(name.is_ascii() && name.len() < 256);
    out.push(tag::SMALL_ATOM);
    out.push(u8::try_from(name.len()).expect("atom name is short"));
    out.extend_from_slice(name.as_bytes());
}

fn write_binary(out: &mut Vec<u8>, s: &str) -> Result<(), EtfError> {
    out.push(tag::BINARY);
    write_len(out, s.len())?;
    out.extend_from_slice(s.as_bytes());
    Ok(())
}

fn write_integer(out: &mut Vec<u8>, negative: bool, magnitude: u64) {
    if !negative && let Ok(n) = u8::try_from(magnitude) {
        out.push(tag::SMALL_INTEGER);
        out.push(n);
        return;
    }
    let signed = i64::try_from(magnitude)
        .ok()
        .map(|m| if negative { -m } else { m });
    if let Some(n) = signed.and_then(|n| i32::try_from(n).ok()) {
        out.push(tag::INTEGER);
        out.extend_from_slice(&n.to_be_bytes());
        return;
    }
    // Lay out from the lowest digit, omitting the upper zero bytes
    let bytes = magnitude.to_le_bytes();
    let len = 8 - bytes.iter().rev().take_while(|&&b| b == 0).count();
    out.push(tag::SMALL_BIG);
    out.push(u8::try_from(len).expect("at most 8 bytes"));
    out.push(u8::from(negative));
    out.extend_from_slice(&bytes[..len]);
}

fn write_term(out: &mut Vec<u8>, value: &Value, depth: usize) -> Result<(), EtfError> {
    if depth >= MAX_DEPTH {
        return Err(EtfError::TooDeep);
    }
    match value {
        Value::Null => write_atom(out, "nil"),
        Value::Bool(b) => write_atom(out, if *b { "true" } else { "false" }),
        Value::Number(n) => {
            if let Some(u) = n.as_u64() {
                write_integer(out, false, u);
            } else if let Some(i) = n.as_i64() {
                write_integer(out, i < 0, i.unsigned_abs());
            } else {
                // A serde_json number that is not an integer is a finite f64
                let f = n.as_f64().ok_or(EtfError::Float)?;
                out.push(tag::NEW_FLOAT);
                out.extend_from_slice(&f.to_be_bytes());
            }
        }
        Value::String(s) => write_binary(out, s)?,
        Value::Array(items) => {
            if items.is_empty() {
                out.push(tag::NIL);
            } else {
                out.push(tag::LIST);
                write_len(out, items.len())?;
                for item in items {
                    write_term(out, item, depth + 1)?;
                }
                out.push(tag::NIL);
            }
        }
        Value::Object(map) => {
            out.push(tag::MAP);
            write_len(out, map.len())?;
            for (key, value) in map {
                // Keys are binaries (Discord closes with 4002 on atom keys)
                write_binary(out, key)?;
                write_term(out, value, depth + 1)?;
            }
        }
    }
    Ok(())
}

#[cfg(any(test, feature = "testing"))]
pub(crate) mod testing {
    //! Plays Discord's role in tests and builds ETF.
    //!
    //! It is built differently from our [`from_json`](super::from_json) to exercise more of the reading path:
    //! map keys are atoms (`SMALL_ATOM_UTF8_EXT`), null is the `ATOM_EXT` `nil`, and
    //! snowflake-like strings (17 or more digits) are 64-bit integers (`SMALL_BIG_EXT`).

    use serde_json::Value;

    use super::tag;

    /// Turns a JSON value into ETF in the shape Discord sends.
    #[must_use]
    pub fn discord_etf(value: &Value) -> Vec<u8> {
        let mut out = vec![super::VERSION];
        write(&mut out, value);
        out
    }

    fn atom(out: &mut Vec<u8>, name: &str) {
        out.push(tag::SMALL_ATOM_UTF8);
        out.push(u8::try_from(name.len()).unwrap());
        out.extend_from_slice(name.as_bytes());
    }

    fn write(out: &mut Vec<u8>, value: &Value) {
        match value {
            Value::Null => {
                out.push(tag::ATOM);
                out.extend_from_slice(&3u16.to_be_bytes());
                out.extend_from_slice(b"nil");
            }
            Value::Bool(b) => atom(out, if *b { "true" } else { "false" }),
            Value::String(s) if s.len() >= 17 && s.bytes().all(|b| b.is_ascii_digit()) => {
                let n: u64 = s.parse().unwrap();
                out.push(tag::SMALL_BIG);
                out.push(8);
                out.push(0);
                out.extend_from_slice(&n.to_le_bytes());
            }
            Value::String(s) => {
                out.push(tag::BINARY);
                out.extend_from_slice(&u32::try_from(s.len()).unwrap().to_be_bytes());
                out.extend_from_slice(s.as_bytes());
            }
            Value::Number(n) => {
                if let Some(f) = n.as_f64().filter(|_| n.is_f64()) {
                    out.push(tag::NEW_FLOAT);
                    out.extend_from_slice(&f.to_be_bytes());
                } else if let Some(i) = n.as_i64().and_then(|i| i32::try_from(i).ok()) {
                    out.push(tag::INTEGER);
                    out.extend_from_slice(&i.to_be_bytes());
                } else {
                    // Integers exceeding 32 bits always become an 8-byte big
                    let (negative, magnitude) = match n.as_u64() {
                        Some(u) => (false, u),
                        None => (true, n.as_i64().unwrap().unsigned_abs()),
                    };
                    out.push(tag::SMALL_BIG);
                    out.push(8);
                    out.push(u8::from(negative));
                    out.extend_from_slice(&magnitude.to_le_bytes());
                }
            }
            Value::Array(items) if items.is_empty() => out.push(tag::NIL),
            Value::Array(items) => {
                out.push(tag::LIST);
                out.extend_from_slice(&u32::try_from(items.len()).unwrap().to_be_bytes());
                for item in items {
                    write(out, item);
                }
                out.push(tag::NIL);
            }
            Value::Object(map) => {
                out.push(tag::MAP);
                out.extend_from_slice(&u32::try_from(map.len()).unwrap().to_be_bytes());
                for (key, value) in map {
                    atom(out, key);
                    write(out, value);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn json(data: &[u8]) -> Value {
        serde_json::from_str(&to_json(data).unwrap()).unwrap()
    }

    /// Prepends the version byte.
    fn etf(term: &[u8]) -> Vec<u8> {
        let mut out = vec![VERSION];
        out.extend_from_slice(term);
        out
    }

    #[test]
    fn decodes_integers() {
        assert_eq!(to_json(&etf(&[97, 200])).unwrap(), "200");
        assert_eq!(to_json(&etf(&[98, 0xFF, 0xFF, 0xFF, 0xFE])).unwrap(), "-2");
        assert_eq!(
            to_json(&etf(&[98, 0x80, 0, 0, 0])).unwrap(),
            i32::MIN.to_string()
        );
        // Small values stay numbers even as big
        assert_eq!(to_json(&etf(&[110, 2, 0, 0x01, 0x01])).unwrap(), "257");
        assert_eq!(to_json(&etf(&[110, 1, 1, 5])).unwrap(), "-5");
        assert_eq!(to_json(&etf(&[111, 0, 0, 0, 1, 0, 7])).unwrap(), "7");
        // Upper zero bytes are skipped
        assert_eq!(
            to_json(&etf(&[110, 10, 0, 9, 0, 0, 0, 0, 0, 0, 0, 0, 0])).unwrap(),
            "9"
        );
    }

    #[test]
    fn large_integers_become_strings_like_discord_json() {
        // A snowflake (arrives as a 64-bit integer)
        let id: u64 = 1_234_567_890_123_456_789;
        let mut data = vec![110, 8, 0];
        data.extend_from_slice(&id.to_le_bytes());
        assert_eq!(to_json(&etf(&data)).unwrap(), format!("\"{id}\""));
        // Up to 2^53 - 1 it is a number; above that, a string
        let edge = |n: u64| {
            let mut data = vec![110, 8, 0];
            data.extend_from_slice(&n.to_le_bytes());
            to_json(&etf(&data)).unwrap()
        };
        assert_eq!(edge(MAX_SAFE_INTEGER), MAX_SAFE_INTEGER.to_string());
        assert_eq!(
            edge(MAX_SAFE_INTEGER + 1),
            format!("\"{}\"", MAX_SAFE_INTEGER + 1)
        );
        assert_eq!(edge(u64::MAX), format!("\"{}\"", u64::MAX));
        // The same for negative numbers
        let mut data = vec![110, 8, 1];
        data.extend_from_slice(&(1u64 << 63).to_le_bytes());
        assert_eq!(to_json(&etf(&data)).unwrap(), format!("\"{}\"", i64::MIN));
    }

    #[test]
    fn snowflakes_decode_into_model_ids() {
        // Whether it arrives as an integer or a string, it can be read as an oxicord-model ID
        let id: u64 = 1_100_000_000_000_000_001;
        let value = json(&testing::discord_etf(&json!({"id": id.to_string()})));
        assert_eq!(value["id"], id.to_string());
        let user: oxicord_model::UserId = serde_json::from_value(value["id"].clone()).unwrap();
        assert_eq!(user.get(), id);
        let small: oxicord_model::UserId = serde_json::from_value(json(&etf(&[97, 5]))).unwrap();
        assert_eq!(small.get(), 5);
    }

    #[test]
    fn rejects_integers_beyond_64_bits() {
        let mut data = vec![110, 9, 0];
        data.extend_from_slice(&[0; 8]);
        data.push(1);
        assert_eq!(to_json(&etf(&data)), Err(EtfError::BigInteger));
        let mut data = vec![110, 8, 1];
        data.extend_from_slice(&((1u64 << 63) + 1).to_le_bytes());
        assert_eq!(to_json(&etf(&data)), Err(EtfError::BigInteger));
    }

    #[test]
    fn decodes_atoms() {
        assert_eq!(
            to_json(&etf(&[100, 0, 3, b'n', b'i', b'l'])).unwrap(),
            "null"
        );
        assert_eq!(
            to_json(&etf(&[115, 4, b'n', b'u', b'l', b'l'])).unwrap(),
            "null"
        );
        assert_eq!(
            to_json(&etf(&[119, 4, b't', b'r', b'u', b'e'])).unwrap(),
            "true"
        );
        assert_eq!(
            to_json(&etf(&[118, 0, 5, b'f', b'a', b'l', b's', b'e'])).unwrap(),
            "false"
        );
        // Other atoms are strings. Latin-1 atoms are converted to UTF-8 too
        assert_eq!(to_json(&etf(&[115, 2, b'o', b'k'])).unwrap(), "\"ok\"");
        assert_eq!(to_json(&etf(&[100, 0, 1, 0xE9])).unwrap(), "\"é\"");
        assert_eq!(
            to_json(&etf(&[119, 3, 0xE3, 0x81, 0x82])).unwrap(),
            "\"あ\""
        );
    }

    #[test]
    fn decodes_binaries_as_strings() {
        let s = "やっほ \"quoted\" \\ \n\t\u{1}";
        let mut data = vec![109];
        data.extend_from_slice(&u32::try_from(s.len()).unwrap().to_be_bytes());
        data.extend_from_slice(s.as_bytes());
        assert_eq!(json(&etf(&data)), json!(s));
        // Non-UTF-8 is an error
        assert_eq!(to_json(&etf(&[109, 0, 0, 0, 1, 0xFF])), Err(EtfError::Utf8));
    }

    #[test]
    fn decodes_floats() {
        let mut data = vec![70];
        data.extend_from_slice(&1.5f64.to_be_bytes());
        assert_eq!(to_json(&etf(&data)).unwrap(), "1.5");
        // The old form (a string)
        let mut data = vec![99];
        let mut text = format!("{:.20e}", -0.25f64).into_bytes();
        text.resize(31, 0);
        data.extend_from_slice(&text);
        assert_eq!(json(&etf(&data)), json!(-0.25));
        let mut data = vec![70];
        data.extend_from_slice(&f64::NAN.to_be_bytes());
        assert_eq!(to_json(&etf(&data)), Err(EtfError::Float));
    }

    #[test]
    fn decodes_lists_tuples_and_strings() {
        assert_eq!(to_json(&etf(&[106])).unwrap(), "[]");
        // [1, nil]
        assert_eq!(
            to_json(&etf(&[
                108, 0, 0, 0, 2, 97, 1, 115, 3, b'n', b'i', b'l', 106
            ]))
            .unwrap(),
            "[1,null]"
        );
        // A list of only small integers (Erlang's STRING_EXT) is an array of integers (Identify's shard, etc.)
        assert_eq!(to_json(&etf(&[107, 0, 2, 0, 2])).unwrap(), "[0,2]");
        // Tuples are arrays too
        assert_eq!(to_json(&etf(&[104, 2, 97, 1, 97, 2])).unwrap(), "[1,2]");
        assert_eq!(to_json(&etf(&[105, 0, 0, 0, 1, 97, 3])).unwrap(), "[3]");
        // A list whose tail is not [] cannot be JSON
        assert_eq!(
            to_json(&etf(&[108, 0, 0, 0, 1, 97, 1, 97, 2])),
            Err(EtfError::ImproperList)
        );
    }

    #[test]
    fn decodes_maps_with_atom_binary_and_integer_keys() {
        let data = etf(&[
            116, 0, 0, 0, 3, //
            119, 1, b'a', 97, 1, //
            109, 0, 0, 0, 1, b'b', 106, //
            97, 7, 115, 3, b'n', b'i', b'l',
        ]);
        assert_eq!(json(&data), json!({"a": 1, "b": [], "7": null}));
        // Big integer keys are read as SMALL_BIG_EXT or LARGE_BIG_EXT (the same as values)
        let data = etf(&[
            116, 0, 0, 0, 2, //
            110, 1, 1, 9, 97, 1, //
            111, 0, 0, 0, 2, 0, 0x01, 0x01, 97, 2,
        ]);
        assert_eq!(json(&data), json!({"-9": 1, "257": 2}));
        // A map cannot be a key
        assert_eq!(
            to_json(&etf(&[116, 0, 0, 0, 1, 116, 0, 0, 0, 0, 97, 1])),
            Err(EtfError::MapKey)
        );
    }

    #[test]
    fn rejects_malformed_data() {
        assert_eq!(to_json(&[]), Err(EtfError::Eof));
        assert_eq!(to_json(&[130, 106]), Err(EtfError::Version));
        assert_eq!(to_json(&etf(&[])), Err(EtfError::Eof));
        assert_eq!(to_json(&etf(&[106, 106])), Err(EtfError::Trailing(1)));
        // Only the length is large (no allocation by trusting it)
        assert_eq!(
            to_json(&etf(&[109, 0xFF, 0xFF, 0xFF, 0xFF, b'a'])),
            Err(EtfError::Eof)
        );
        assert_eq!(
            to_json(&etf(&[108, 0xFF, 0xFF, 0xFF, 0xFF, 106])),
            Err(EtfError::Eof)
        );
        assert_eq!(
            to_json(&etf(&[116, 0xFF, 0xFF, 0xFF, 0xFF])),
            Err(EtfError::Eof)
        );
        // Compressed terms, pids, and other things Discord does not use
        assert_eq!(
            to_json(&etf(&[80, 0, 0, 0, 1, 0x78])),
            Err(EtfError::Unsupported(tag::COMPRESSED))
        );
        assert_eq!(to_json(&etf(&[88])), Err(EtfError::Unsupported(88)));
        // Never panics wherever it is cut off
        let full = testing::discord_etf(&json!({
            "op": 0, "t": "MESSAGE_CREATE", "s": 1,
            "d": {"id": "1100000000000000001", "content": "やっほ", "x": [1.5, null, true]}
        }));
        for end in 0..full.len() {
            assert!(to_json(&full[..end]).is_err(), "{end}");
        }
    }

    #[test]
    fn limits_depth() {
        let nested = |depth: usize| {
            let mut data = vec![VERSION];
            for _ in 0..depth {
                data.extend_from_slice(&[108, 0, 0, 0, 1]);
            }
            data.push(106);
            data.extend(std::iter::repeat_n(106, depth));
            data
        };
        // The innermost [] also counts as one level
        assert!(to_json(&nested(MAX_DEPTH - 1)).is_ok());
        assert_eq!(to_json(&nested(MAX_DEPTH)), Err(EtfError::TooDeep));
        // Even overly deep input errors without exhausting the stack
        assert_eq!(to_json(&nested(100_000)), Err(EtfError::TooDeep));
        // JSON at the full limit can still be read by serde_json
        let text = to_json(&nested(MAX_DEPTH - 1)).unwrap();
        assert!(serde_json::from_str::<Value>(&text).is_ok());
        // JSON one level deeper cannot be read by serde_json either (the limit matches serde_json)
        let deeper = format!("[{text}]");
        assert!(serde_json::from_str::<Value>(&deeper).is_err());
    }

    #[test]
    fn limits_json_size() {
        // Control characters grow sixfold in JSON. An error if that exceeds the limit
        let len = MAX_PAYLOAD / 6 + 1;
        let mut data = vec![VERSION, 109];
        data.extend_from_slice(&u32::try_from(len).unwrap().to_be_bytes());
        data.resize(data.len() + len, 1);
        assert_eq!(to_json(&data), Err(EtfError::TooLarge));
        // The same for many small terms in a row (checked with a small limit so it does not take long)
        let n = 1000;
        let mut data = vec![VERSION, 108];
        data.extend_from_slice(&u32::try_from(n).unwrap().to_be_bytes());
        data.resize(data.len() + n, 106);
        data.push(106);
        // 1000 [] and 999 commas, plus the outer [], make 3001 bytes
        assert_eq!(to_json_with_limit(&data, 3001).unwrap().len(), 3001);
        assert_eq!(to_json_with_limit(&data, 3000), Err(EtfError::TooLarge));
    }

    #[test]
    fn encodes_like_erlpack() {
        assert_eq!(
            from_json(&json!(null)).unwrap(),
            etf(&[115, 3, b'n', b'i', b'l'])
        );
        assert_eq!(
            from_json(&json!(true)).unwrap(),
            etf(&[115, 4, b't', b'r', b'u', b'e'])
        );
        assert_eq!(
            from_json(&json!(false)).unwrap(),
            etf(&[115, 5, b'f', b'a', b'l', b's', b'e'])
        );
        assert_eq!(from_json(&json!(7)).unwrap(), etf(&[97, 7]));
        assert_eq!(from_json(&json!(256)).unwrap(), etf(&[98, 0, 0, 1, 0]));
        assert_eq!(
            from_json(&json!(-1)).unwrap(),
            etf(&[98, 0xFF, 0xFF, 0xFF, 0xFF])
        );
        assert_eq!(
            from_json(&json!(1u64 << 40)).unwrap(),
            etf(&[110, 6, 0, 0, 0, 0, 0, 0, 1])
        );
        assert_eq!(
            from_json(&json!(i64::MIN)).unwrap(),
            etf(&[110, 8, 1, 0, 0, 0, 0, 0, 0, 0, 0x80])
        );
        let mut float = vec![70];
        float.extend_from_slice(&0.5f64.to_be_bytes());
        assert_eq!(from_json(&json!(0.5)).unwrap(), etf(&float));
        assert_eq!(
            from_json(&json!("あ")).unwrap(),
            etf(&[109, 0, 0, 0, 3, 0xE3, 0x81, 0x82])
        );
        assert_eq!(from_json(&json!([])).unwrap(), etf(&[106]));
        assert_eq!(
            from_json(&json!([1, 2])).unwrap(),
            etf(&[108, 0, 0, 0, 2, 97, 1, 97, 2, 106])
        );
        // Keys are binaries (Discord closes with 4002 on atom keys)
        assert_eq!(
            from_json(&json!({"op": 1})).unwrap(),
            etf(&[116, 0, 0, 0, 1, 109, 0, 0, 0, 2, b'o', b'p', 97, 1])
        );
    }

    #[test]
    fn round_trips() {
        let value = json!({
            "op": 2,
            "d": {
                "token": "t",
                "intents": 513,
                "properties": {"os": "linux", "browser": "oxicord", "device": "oxicord"},
                "shard": [1, 2],
                "presence": {"since": null, "activities": [], "status": "online", "afk": false},
                "big": 9_007_199_254_740_991u64,
                "negative": -100_000,
                "float": 1.25,
                "nested": [[[]], {"a": [true, null]}],
            }
        });
        assert_eq!(json(&from_json(&value).unwrap()), value);
        assert_eq!(json(&testing::discord_etf(&value)), value);
    }
}
