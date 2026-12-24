//! リクエストの本文 (JSON と `multipart/form-data` と `application/x-www-form-urlencoded`)。

use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use serde_json::Value;

use crate::request::percent_encode;

/// リクエストの本文。
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum Body {
    /// 本文なし。
    Empty,
    /// JSON にしたバイト列 ([`Body::json`] で作る)。
    Json(Vec<u8>),
    /// `multipart/form-data` (ファイルを送るとき)。
    Multipart(Form),
    /// `application/x-www-form-urlencoded` (`OAuth2` のトークンの URL だけが使う)。
    UrlEncoded(UrlEncoded),
}

impl Body {
    /// 値を JSON にした本文。
    pub fn json<T: Serialize + ?Sized>(value: &T) -> Result<Self, serde_json::Error> {
        serde_json::to_vec(value).map(Self::Json)
    }

    /// ファイルがなければ JSON、あれば `payload_json` と `files[n]` の multipart にする
    /// (メッセージの送信・編集、Webhook の実行など)。
    ///
    /// 本文の `attachments` の `id` には、`files` の中の位置 (0 から) を入れる。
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

/// 送るファイル。
#[derive(Clone, PartialEq, Eq)]
pub struct File {
    /// ファイル名 (Discord に表示される)。
    pub name: String,
    /// MIME の種類 (`image/png` など)。None なら `application/octet-stream`。
    pub content_type: Option<String>,
    /// 中身。
    pub data: Vec<u8>,
}

impl File {
    /// MIME の種類を付けずに作る ([`File::content_type`] で足す)。
    #[must_use]
    pub fn new(name: impl Into<String>, data: impl Into<Vec<u8>>) -> Self {
        Self {
            name: name.into(),
            content_type: None,
            data: data.into(),
        }
    }

    /// MIME の種類 (`image/png` など)。
    #[must_use]
    pub fn content_type(mut self, content_type: impl Into<String>) -> Self {
        self.content_type = Some(content_type.into());
        self
    }
}

// 中身はログに出さない (大きく、秘密のこともある)。
impl fmt::Debug for File {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("File")
            .field("name", &self.name)
            .field("content_type", &self.content_type)
            .field("len", &self.data.len())
            .finish_non_exhaustive()
    }
}

/// `multipart/form-data` の本文。部分 ([`Part`]) を順に並べたもの。
#[derive(Debug, Clone, Default)]
pub struct Form {
    parts: Vec<Part>,
}

/// multipart の 1 つの部分。
#[derive(Clone, PartialEq, Eq)]
pub struct Part {
    /// 部分の名前 (`payload_json`、`files[0]` など)。
    pub name: String,
    /// ファイル名。ファイルのときだけ。
    pub filename: Option<String>,
    /// 部分の `Content-Type`。None なら付けない。
    pub content_type: Option<String>,
    /// 中身。
    pub data: Vec<u8>,
}

// 中身はログに出さない (大きく、秘密のこともある)。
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

    /// 文字の部分を足す。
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

    /// JSON の部分を足す (`payload_json` など)。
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

    /// 構造体の項目を、1 つずつ文字の部分として足す (スタンプの作成など、
    /// JSON を使わない multipart 用)。null の項目は省く。文字列以外は JSON の形で書く。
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

    /// ファイルの部分を足す。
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

    /// ファイルを `files[0]`, `files[1]`, ... として足す。
    #[must_use]
    pub fn files(mut self, files: &[File]) -> Self {
        for (i, file) in files.iter().enumerate() {
            self = self.file(format!("files[{i}]"), file);
        }
        self
    }

    /// 足した部分 (足した順)。
    #[must_use]
    pub fn parts(&self) -> &[Part] {
        &self.parts
    }

    /// 本文のバイト列と、`Content-Type` の値。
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

    /// どの部分の中身にも現れない区切り。
    fn boundary(&self) -> String {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.subsec_nanos());
        loop {
            let n = COUNTER.fetch_add(1, Ordering::Relaxed);
            let boundary = format!("rikka-boundary-{nanos:08x}{n:08x}");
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

/// `application/x-www-form-urlencoded` の本文。名前と値の組を、足した順に並べたもの。
///
/// 値には秘密 (クライアントの秘密・認可コード・トークン) が入るので、Debug には名前だけを出す。
#[derive(Clone, Default, PartialEq, Eq)]
pub struct UrlEncoded {
    pairs: Vec<(String, String)>,
}

impl UrlEncoded {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// 項目を足す。
    #[must_use]
    pub fn field(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.pairs.push((name.into(), value.into()));
        self
    }

    /// 足した項目 (名前と、エンコードする前の値)。
    #[must_use]
    pub fn pairs(&self) -> &[(String, String)] {
        &self.pairs
    }

    /// `a=1&b=2` の形。英数字と `-_.~` 以外は `%XX` にする (空白も `%20`)。
    #[must_use]
    pub fn encode(&self) -> String {
        self.pairs
            .iter()
            .map(|(k, v)| format!("{}={}", percent_encode(k), percent_encode(v)))
            .collect::<Vec<_>>()
            .join("&")
    }
}

// 値は秘密のことがあるので出さない。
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

/// `name="..."` の中に入れられるようにする (HTML の form と同じく `"` と改行を `%XX` に)。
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
