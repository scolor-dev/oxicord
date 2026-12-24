//! Request bodies (JSON, `multipart/form-data`, and `application/x-www-form-urlencoded`).

use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use serde_json::Value;

use crate::request::percent_encode;

/// A request body.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum Body {
    /// No body.
    Empty,
    /// Bytes encoded as JSON (built with [`Body::json`]).
    Json(Vec<u8>),
    /// `multipart/form-data` (for sending files).
    Multipart(Form),
    /// `application/x-www-form-urlencoded` (used only by the `OAuth2` token URL).
    UrlEncoded(UrlEncoded),
}

impl Body {
    /// A body holding the value encoded as JSON.
    pub fn json<T: Serialize + ?Sized>(value: &T) -> Result<Self, serde_json::Error> {
        serde_json::to_vec(value).map(Self::Json)
    }

    /// JSON if there are no files; otherwise multipart with `payload_json` and `files[n]`
    /// (sending and editing messages, executing Webhooks, etc.).
    ///
    /// Set the `id` of each entry in the body's `attachments` to its position in `files` (from 0).
    pub fn json_with_files<T: Serialize + ?Sized>(
        value: &T,
        files: &[File],
    ) -> Result<Self, serde_json::Error> {
        if files.is_empty() {
            return Self::json(value);
        }
        Ok(Self::Multipart(
            Form::new().json("payload_json", value)?.files(files),
        ))
    }
}

/// A file to send.
#[derive(Clone, PartialEq, Eq)]
pub struct File {
    /// The file name (shown in Discord).
    pub name: String,
    /// The MIME type (`image/png`, etc.). None means `application/octet-stream`.
    pub content_type: Option<String>,
    /// The contents.
    pub data: Vec<u8>,
}

impl File {
    /// Creates a file without a MIME type (add one with [`File::content_type`]).
    #[must_use]
    pub fn new(name: impl Into<String>, data: impl Into<Vec<u8>>) -> Self {
        Self {
            name: name.into(),
            content_type: None,
            data: data.into(),
        }
    }

    /// The MIME type (`image/png`, etc.).
    #[must_use]
    pub fn content_type(mut self, content_type: impl Into<String>) -> Self {
        self.content_type = Some(content_type.into());
        self
    }
}

// The contents are never logged (they can be large, and may be secret)
impl fmt::Debug for File {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("File")
            .field("name", &self.name)
            .field("content_type", &self.content_type)
            .field("len", &self.data.len())
            .finish_non_exhaustive()
    }
}

/// A `multipart/form-data` body. A sequence of parts ([`Part`]).
#[derive(Debug, Clone, Default)]
pub struct Form {
    parts: Vec<Part>,
}

/// One part of a multipart body.
#[derive(Clone, PartialEq, Eq)]
pub struct Part {
    /// The part name (`payload_json`, `files[0]`, etc.).
    pub name: String,
    /// The file name. Only for files.
    pub filename: Option<String>,
    /// The part's `Content-Type`. None means none is sent.
    pub content_type: Option<String>,
    /// The contents.
    pub data: Vec<u8>,
}

// The contents are never logged (they can be large, and may be secret)
impl fmt::Debug for Part {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Part")
            .field("name", &self.name)
            .field("filename", &self.filename)
            .field("content_type", &self.content_type)
            .field("len", &self.data.len())
            .finish_non_exhaustive()
    }
}

impl Form {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a text part.
    #[must_use]
    pub fn text(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.parts.push(Part {
            name: name.into(),
            filename: None,
            content_type: None,
            data: value.into().into_bytes(),
        });
        self
    }

    /// Adds a JSON part (`payload_json`, etc.).
    pub fn json<T: Serialize + ?Sized>(
        mut self,
        name: impl Into<String>,
        value: &T,
    ) -> Result<Self, serde_json::Error> {
        self.parts.push(Part {
            name: name.into(),
            filename: None,
            content_type: Some("application/json".into()),
            data: serde_json::to_vec(value)?,
        });
        Ok(self)
    }

    /// Adds each field of a struct as its own text part (for multipart bodies that do not use
    /// JSON, such as creating stickers). Null fields are skipped. Non-strings are written as JSON.
    pub fn fields<T: Serialize + ?Sized>(mut self, value: &T) -> Result<Self, serde_json::Error> {
        let Value::Object(map) = serde_json::to_value(value)? else {
            return Err(<serde_json::Error as serde::ser::Error>::custom(
                "multipart fields must be an object",
            ));
        };
        for (name, v) in map {
            match v {
                Value::Null => {}
                Value::String(s) => self = self.text(name, s),
                v => self = self.text(name, v.to_string()),
            }
        }
        Ok(self)
    }

    /// Adds a file part.
    #[must_use]
    pub fn file(mut self, name: impl Into<String>, file: &File) -> Self {
        self.parts.push(Part {
            name: name.into(),
            filename: Some(file.name.clone()),
            content_type: Some(
                file.content_type
                    .clone()
                    .unwrap_or_else(|| "application/octet-stream".into()),
            ),
            data: file.data.clone(),
        });
        self
    }

    /// Adds files as `files[0]`, `files[1]`, ...
    #[must_use]
    pub fn files(mut self, files: &[File]) -> Self {
        for (i, file) in files.iter().enumerate() {
            self = self.file(format!("files[{i}]"), file);
        }
        self
    }

    /// The parts added (in the order added).
    #[must_use]
    pub fn parts(&self) -> &[Part] {
        &self.parts
    }

    /// The body bytes and the `Content-Type` value.
    pub(crate) fn encode(&self) -> (Vec<u8>, String) {
        let boundary = self.boundary();
        let mut out = Vec::new();
        for part in &self.parts {
            out.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
            let mut disposition = format!(
                "Content-Disposition: form-data; name=\"{}\"",
                escape_quoted(&part.name)
            );
            if let Some(filename) = &part.filename {
                disposition += &format!("; filename=\"{}\"", escape_quoted(filename));
            }
            out.extend_from_slice(disposition.as_bytes());
            out.extend_from_slice(b"\r\n");
            if let Some(content_type) = &part.content_type {
                out.extend_from_slice(format!("Content-Type: {content_type}\r\n").as_bytes());
            }
            out.extend_from_slice(b"\r\n");
            out.extend_from_slice(&part.data);
            out.extend_from_slice(b"\r\n");
        }
        out.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
        (out, format!("multipart/form-data; boundary={boundary}"))
    }

    /// A boundary that appears in the contents of no part.
    fn boundary(&self) -> String {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.subsec_nanos());
        loop {
            let n = COUNTER.fetch_add(1, Ordering::Relaxed);
            let boundary = format!("oxicord-boundary-{nanos:08x}{n:08x}");
            let needle = boundary.as_bytes();
            let clash = self.parts.iter().any(|p| {
                p.data.windows(needle.len()).any(|w| w == needle)
                    || p.name.contains(&boundary)
                    || p.filename.as_ref().is_some_and(|f| f.contains(&boundary))
            });
            if !clash {
                return boundary;
            }
        }
    }
}

/// An `application/x-www-form-urlencoded` body. Name-value pairs, in the order added.
///
/// Values hold secrets (client secrets, authorization codes, tokens), so Debug shows only the names.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct UrlEncoded {
    pairs: Vec<(String, String)>,
}

impl UrlEncoded {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a field.
    #[must_use]
    pub fn field(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.pairs.push((name.into(), value.into()));
        self
    }

    /// The fields added (names and values before encoding).
    #[must_use]
    pub fn pairs(&self) -> &[(String, String)] {
        &self.pairs
    }

    /// The `a=1&b=2` form. Everything except alphanumerics and `-_.~` becomes `%XX` (spaces too, as `%20`).
    #[must_use]
    pub fn encode(&self) -> String {
        self.pairs
            .iter()
            .map(|(k, v)| format!("{}={}", percent_encode(k), percent_encode(v)))
            .collect::<Vec<_>>()
            .join("&")
    }
}

// Values may be secret, so they are not shown
impl fmt::Debug for UrlEncoded {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UrlEncoded")
            .field(
                "names",
                &self
                    .pairs
                    .iter()
                    .map(|(k, _)| k.as_str())
                    .collect::<Vec<_>>(),
            )
            .finish_non_exhaustive()
    }
}

/// Makes a value safe to put inside `name="..."` (like HTML forms, `"` and newlines become `%XX`).
fn escape_quoted(s: &str) -> String {
    s.replace('"', "%22")
        .replace('\r', "%0D")
        .replace('\n', "%0A")
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn sends_json_without_files_and_multipart_with_files() {
        let payload = json!({"content": "hi", "attachments": [{"id": 0}]});
        assert!(matches!(
            Body::json_with_files(&payload, &[]).unwrap(),
            Body::Json(_)
        ));

        let files = [
            File::new("a.png", b"PNG".to_vec()).content_type("image/png"),
            File::new("b\".txt", b"text".to_vec()),
        ];
        let Body::Multipart(form) = Body::json_with_files(&payload, &files).unwrap() else {
            panic!("not multipart");
        };
        let names: Vec<_> = form.parts().iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["payload_json", "files[0]", "files[1]"]);

        let (bytes, content_type) = form.encode();
        let boundary = content_type
            .strip_prefix("multipart/form-data; boundary=")
            .unwrap();
        let text = String::from_utf8(bytes).unwrap();
        let expected = format!(
            "--{boundary}\r\n\
             Content-Disposition: form-data; name=\"payload_json\"\r\n\
             Content-Type: application/json\r\n\r\n\
             {payload}\r\n\
             --{boundary}\r\n\
             Content-Disposition: form-data; name=\"files[0]\"; filename=\"a.png\"\r\n\
             Content-Type: image/png\r\n\r\n\
             PNG\r\n\
             --{boundary}\r\n\
             Content-Disposition: form-data; name=\"files[1]\"; filename=\"b%22.txt\"\r\n\
             Content-Type: application/octet-stream\r\n\r\n\
             text\r\n\
             --{boundary}--\r\n"
        );
        assert_eq!(text, expected);
    }

    #[test]
    fn writes_fields_as_text_parts() {
        let form = Form::new()
            .fields(&json!({"name": "n", "tags": "t", "description": null, "n": 1}))
            .unwrap();
        let parts: Vec<_> = form
            .parts()
            .iter()
            .map(|p| {
                (
                    p.name.as_str(),
                    String::from_utf8_lossy(&p.data).into_owned(),
                )
            })
            .collect();
        assert_eq!(
            parts,
            [
                ("n", "1".into()),
                ("name", "n".into()),
                ("tags", "t".into())
            ]
        );
    }

    #[test]
    fn encodes_url_encoded_bodies_and_hides_values() {
        let body = UrlEncoded::new()
            .field("grant_type", "authorization_code")
            .field("code", "secret code&=")
            .field("redirect_uri", "https://example.com/cb?x=ü");
        assert_eq!(
            body.encode(),
            "grant_type=authorization_code&code=secret%20code%26%3D\
             &redirect_uri=https%3A%2F%2Fexample.com%2Fcb%3Fx%3D%C3%BC"
        );
        let shown = format!("{:?}", Body::UrlEncoded(body));
        assert!(
            shown.contains("grant_type") && shown.contains("code"),
            "{shown}"
        );
        assert!(
            !shown.contains("secret") && !shown.contains("authorization_code"),
            "{shown}"
        );
    }

    #[test]
    fn hides_file_contents_from_debug() {
        let file = File::new("a", b"secret".to_vec());
        let form = Form::new().file("file", &file);
        assert!(!format!("{file:?} {form:?}").contains("secret"));
    }
}
