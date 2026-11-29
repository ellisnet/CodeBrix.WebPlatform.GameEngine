//! A small JSON reader and writer: [`JsonValue`], [`parse`], [`JsonValue::to_json_string`] and
//! [`JsonValue::to_json_pretty`].
//!
//! The engine's JSON formats (the `.gts` tilesheet definition, the input-profile format) are read
//! and written with it, so the crate needs no JSON dependency. It reads strict JSON (RFC 8259):
//! no comments, no trailing commas. An object keeps its keys in the order they were written.
//!
//! A REPEATED KEY follows System.Text.Json (the files are shared with the .NET engine): the LAST
//! value wins, at the place where the key was first written.

use crate::error::EngineError;

/// The deepest nesting of arrays and objects [`parse`] accepts.
pub const MAX_DEPTH: usize = 128;

/// One JSON value.
#[derive(Clone, Debug, PartialEq)]
pub enum JsonValue {
    /// `null`.
    Null,
    /// `true` or `false`.
    Bool(bool),
    /// A number.
    Number(f64),
    /// A string.
    String(String),
    /// An array.
    Array(Vec<JsonValue>),
    /// An object, its members in the order written. [`parse`] keeps one member per key (a
    /// repeated key: the last value, at the first one's place); an object built by hand may
    /// repeat a key, and [`JsonValue::get`] then finds the last.
    Object(Vec<(String, JsonValue)>),
}

impl JsonValue {
    /// The member of an object with this key (the last, if repeated - as System.Text.Json).
    pub fn get(&self, key: &str) -> Option<&JsonValue> {
        match self {
            JsonValue::Object(members) => members.iter().rev().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    /// The string, if this is one.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            JsonValue::String(s) => Some(s),
            _ => None,
        }
    }

    /// The number, if this is one.
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            JsonValue::Number(n) => Some(*n),
            _ => None,
        }
    }

    /// The number as a whole number, if this is a number without a fraction that fits.
    pub fn as_i64(&self) -> Option<i64> {
        let n = self.as_f64()?;
        if n.fract() == 0.0 && n >= i64::MIN as f64 && n <= i64::MAX as f64 {
            Some(n as i64)
        } else {
            None
        }
    }

    /// The boolean, if this is one.
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            JsonValue::Bool(b) => Some(*b),
            _ => None,
        }
    }

    /// The items, if this is an array.
    pub fn as_array(&self) -> Option<&[JsonValue]> {
        match self {
            JsonValue::Array(items) => Some(items),
            _ => None,
        }
    }

    /// The members, if this is an object.
    pub fn as_object(&self) -> Option<&[(String, JsonValue)]> {
        match self {
            JsonValue::Object(members) => Some(members),
            _ => None,
        }
    }

    /// Whether this is `null`.
    pub fn is_null(&self) -> bool {
        matches!(self, JsonValue::Null)
    }

    /// The value written as compact JSON. A number that is not finite is written as `null`
    /// (JSON has no form for it).
    pub fn to_json_string(&self) -> String {
        let mut out = String::new();
        write_value(self, &mut out, None, 0);
        out
    }

    /// The value written as indented JSON (two spaces), ending without a newline.
    pub fn to_json_pretty(&self) -> String {
        let mut out = String::new();
        write_value(self, &mut out, Some(2), 0);
        out
    }
}

impl From<&str> for JsonValue {
    fn from(value: &str) -> JsonValue {
        JsonValue::String(value.to_string())
    }
}

impl From<String> for JsonValue {
    fn from(value: String) -> JsonValue {
        JsonValue::String(value)
    }
}

impl From<f64> for JsonValue {
    fn from(value: f64) -> JsonValue {
        JsonValue::Number(value)
    }
}

impl From<bool> for JsonValue {
    fn from(value: bool) -> JsonValue {
        JsonValue::Bool(value)
    }
}

/// Reads one JSON document (whitespace around it allowed, nothing else after it).
pub fn parse(text: &str) -> Result<JsonValue, EngineError> {
    let mut parser = Parser { bytes: text.as_bytes(), text, pos: 0 };
    parser.skip_whitespace();
    let value = parser.value(0)?;
    parser.skip_whitespace();
    if parser.pos != parser.bytes.len() {
        return Err(parser.error("unexpected text after the JSON value"));
    }
    Ok(value)
}

struct Parser<'a> {
    bytes: &'a [u8],
    text: &'a str,
    pos: usize,
}

impl<'a> Parser<'a> {
    fn error(&self, message: &str) -> EngineError {
        // The position may be inside a multi-byte character (an escape of one): report the
        // character it is in.
        let mut at = self.pos.min(self.text.len());
        while !self.text.is_char_boundary(at) {
            at -= 1;
        }
        let before = &self.text[..at];
        let line = before.matches('\n').count() + 1;
        let column = before.rsplit('\n').next().map(|s| s.chars().count()).unwrap_or(0) + 1;
        EngineError::format("JSON", format!("{message} (line {line}, column {column})"))
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn skip_whitespace(&mut self) {
        while let Some(b' ' | b'\t' | b'\n' | b'\r') = self.peek() {
            self.pos += 1;
        }
    }

    fn expect_word(&mut self, word: &str, value: JsonValue) -> Result<JsonValue, EngineError> {
        if self.bytes[self.pos..].starts_with(word.as_bytes()) {
            self.pos += word.len();
            Ok(value)
        } else {
            Err(self.error("unexpected character"))
        }
    }

    fn value(&mut self, depth: usize) -> Result<JsonValue, EngineError> {
        if depth > MAX_DEPTH {
            return Err(self.error("the document is nested too deeply"));
        }
        match self.peek() {
            None => Err(self.error("the document ends where a value was expected")),
            Some(b'n') => self.expect_word("null", JsonValue::Null),
            Some(b't') => self.expect_word("true", JsonValue::Bool(true)),
            Some(b'f') => self.expect_word("false", JsonValue::Bool(false)),
            Some(b'"') => Ok(JsonValue::String(self.string()?)),
            Some(b'[') => self.array(depth),
            Some(b'{') => self.object(depth),
            Some(b'-' | b'0'..=b'9') => self.number(),
            Some(_) => Err(self.error("unexpected character")),
        }
    }

    fn array(&mut self, depth: usize) -> Result<JsonValue, EngineError> {
        self.pos += 1;
        let mut items = Vec::new();
        self.skip_whitespace();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(JsonValue::Array(items));
        }
        loop {
            self.skip_whitespace();
            items.push(self.value(depth + 1)?);
            self.skip_whitespace();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Ok(JsonValue::Array(items));
                }
                _ => return Err(self.error("expected ',' or ']' in an array")),
            }
        }
    }

    fn object(&mut self, depth: usize) -> Result<JsonValue, EngineError> {
        self.pos += 1;
        let mut members: Vec<(String, JsonValue)> = Vec::new();
        let mut index: Option<std::collections::HashMap<String, usize>> = None;
        self.skip_whitespace();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(JsonValue::Object(members));
        }
        loop {
            self.skip_whitespace();
            if self.peek() != Some(b'"') {
                return Err(self.error("expected a member name in quotes"));
            }
            let key = self.string()?;
            self.skip_whitespace();
            if self.peek() != Some(b':') {
                return Err(self.error("expected ':' after a member name"));
            }
            self.pos += 1;
            self.skip_whitespace();
            let value = self.value(depth + 1)?;
            // A repeated key: the last value wins, at the first one's place (System.Text.Json).
            // Large objects find their keys through a map, so this stays linear.
            let existing = match &index {
                Some(map) => map.get(&key).copied(),
                None => members.iter().position(|(k, _)| *k == key),
            };
            match existing {
                Some(i) => members[i].1 = value,
                None => {
                    if let Some(map) = &mut index {
                        map.insert(key.clone(), members.len());
                    }
                    members.push((key, value));
                    if index.is_none() && members.len() > 32 {
                        index = Some(members.iter().enumerate().map(|(i, (k, _))| (k.clone(), i)).collect());
                    }
                }
            }
            self.skip_whitespace();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(JsonValue::Object(members));
                }
                _ => return Err(self.error("expected ',' or '}' in an object")),
            }
        }
    }

    fn number(&mut self) -> Result<JsonValue, EngineError> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        match self.peek() {
            Some(b'0') => self.pos += 1,
            Some(b'1'..=b'9') => {
                while let Some(b'0'..=b'9') = self.peek() {
                    self.pos += 1;
                }
            }
            _ => return Err(self.error("a number needs a digit")),
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(self.error("a number needs a digit after '.'"));
            }
            while let Some(b'0'..=b'9') = self.peek() {
                self.pos += 1;
            }
        }
        if let Some(b'e' | b'E') = self.peek() {
            self.pos += 1;
            if let Some(b'+' | b'-') = self.peek() {
                self.pos += 1;
            }
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(self.error("a number needs a digit in its exponent"));
            }
            while let Some(b'0'..=b'9') = self.peek() {
                self.pos += 1;
            }
        }
        let text = &self.text[start..self.pos];
        let value: f64 = text.parse().map_err(|_| self.error("the number could not be read"))?;
        if !value.is_finite() {
            return Err(self.error("the number is too large"));
        }
        Ok(JsonValue::Number(value))
    }

    fn hex4(&mut self) -> Result<u32, EngineError> {
        let digits = self.bytes.get(self.pos..self.pos + 4).filter(|d| d.iter().all(u8::is_ascii_hexdigit)).ok_or_else(|| self.error("a \\u escape needs four hex digits"))?;
        let value = digits.iter().fold(0u32, |acc, d| (acc << 4) | (*d as char).to_digit(16).unwrap_or(0));
        self.pos += 4;
        Ok(value)
    }

    fn string(&mut self) -> Result<String, EngineError> {
        self.pos += 1;
        let mut out = String::new();
        loop {
            let start = self.pos;
            while let Some(b) = self.peek() {
                if b == b'"' || b == b'\\' || b < 0x20 {
                    break;
                }
                self.pos += 1;
            }
            out.push_str(&self.text[start..self.pos]);
            match self.peek() {
                None => return Err(self.error("a string is not closed")),
                Some(b'"') => {
                    self.pos += 1;
                    return Ok(out);
                }
                Some(b'\\') => {
                    self.pos += 1;
                    let escape = self.peek().ok_or_else(|| self.error("a string is not closed"))?;
                    self.pos += 1;
                    match escape {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let first = self.hex4()?;
                            let code = if (0xD800..0xDC00).contains(&first) {
                                if !self.bytes[self.pos..].starts_with(b"\\u") {
                                    return Err(self.error("a surrogate pair is incomplete"));
                                }
                                self.pos += 2;
                                let second = self.hex4()?;
                                if !(0xDC00..0xE000).contains(&second) {
                                    return Err(self.error("a surrogate pair is incomplete"));
                                }
                                0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00)
                            } else if (0xDC00..0xE000).contains(&first) {
                                return Err(self.error("a lone low surrogate"));
                            } else {
                                first
                            };
                            out.push(char::from_u32(code).ok_or_else(|| self.error("an escape is not a character"))?);
                        }
                        _ => return Err(self.error("an unknown escape in a string")),
                    }
                }
                Some(_) => return Err(self.error("a control character inside a string")),
            }
        }
    }
}

fn write_string(text: &str, out: &mut String) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

fn write_number(n: f64, out: &mut String) {
    if !n.is_finite() {
        out.push_str("null");
    } else if n.fract() == 0.0 && n.abs() < 1e15 {
        out.push_str(&format!("{}", n as i64));
    } else {
        out.push_str(&format!("{n}"));
    }
}

fn newline(out: &mut String, indent: Option<usize>, level: usize) {
    if let Some(width) = indent {
        out.push('\n');
        for _ in 0..width * level {
            out.push(' ');
        }
    }
}

fn write_value(value: &JsonValue, out: &mut String, indent: Option<usize>, level: usize) {
    match value {
        JsonValue::Null => out.push_str("null"),
        JsonValue::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        JsonValue::Number(n) => write_number(*n, out),
        JsonValue::String(s) => write_string(s, out),
        JsonValue::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                newline(out, indent, level + 1);
                write_value(item, out, indent, level + 1);
            }
            if !items.is_empty() {
                newline(out, indent, level);
            }
            out.push(']');
        }
        JsonValue::Object(members) => {
            out.push('{');
            for (i, (key, item)) in members.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                newline(out, indent, level + 1);
                write_string(key, out);
                out.push(':');
                if indent.is_some() {
                    out.push(' ');
                }
                write_value(item, out, indent, level + 1);
            }
            if !members.is_empty() {
                newline(out, indent, level);
            }
            out.push('}');
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_every_kind_of_value() {
        let v = parse(r#" { "a": [1, -2.5, 3e2, true, false, null], "b": "x\"\n\u00e9\ud83d\ude00", "c": {} } "#).unwrap();
        let a = v.get("a").unwrap().as_array().unwrap();
        assert_eq!(a[0].as_i64(), Some(1));
        assert_eq!(a[1].as_f64(), Some(-2.5));
        assert_eq!(a[2].as_f64(), Some(300.0));
        assert_eq!(a[3].as_bool(), Some(true));
        assert!(a[5].is_null());
        assert_eq!(v.get("b").unwrap().as_str(), Some("x\"\né😀"));
        assert_eq!(v.get("c").unwrap().as_object().unwrap().len(), 0);
        assert!(v.get("missing").is_none());
        assert!(a[0].get("x").is_none());
        assert_eq!(a[1].as_i64(), None);
    }

    #[test]
    fn keeps_member_order() {
        let v = parse(r#"{"z":1,"a":2,"m":3}"#).unwrap();
        let keys: Vec<&str> = v.as_object().unwrap().iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(keys, ["z", "a", "m"]);
    }

    #[test]
    fn refuses_what_strict_json_refuses() {
        for bad in ["", "[1,]", "{\"a\":1,}", "01", "1.", "-", "{a:1}", "'x'", "[1 2]", "\"\t\"", "\"\\x\"", "nul", "1 2", "\"abc", "\"\\ud800\"", "\"\\udc00\"", "1e", "[", "{\"a\" 1}"] {
            assert!(parse(bad).is_err(), "accepted {bad:?}");
        }
    }

    #[test]
    fn errors_say_where() {
        let error = parse("{\n  \"a\": x\n}").unwrap_err().to_string();
        assert!(error.contains("line 2, column 8"), "{error}");
    }

    #[test]
    fn depth_is_limited() {
        let deep = "[".repeat(MAX_DEPTH + 2) + &"]".repeat(MAX_DEPTH + 2);
        assert!(parse(&deep).is_err());
        let ok = "[".repeat(10) + &"]".repeat(10);
        assert!(parse(&ok).is_ok());
    }

    #[test]
    fn writes_and_reads_back() {
        let value = JsonValue::Object(vec![
            ("name".into(), "Classic \"one\"\n".into()),
            ("n".into(), JsonValue::Number(2.0)),
            ("f".into(), JsonValue::Number(0.35)),
            ("bad".into(), JsonValue::Number(f64::NAN)),
            ("list".into(), JsonValue::Array(vec![true.into(), JsonValue::Null, JsonValue::Array(vec![])])),
            ("ctl".into(), "\u{1}".into()),
        ]);
        let compact = value.to_json_string();
        assert!(compact.contains("\"n\":2"));
        assert!(compact.contains("\"bad\":null"));
        let back = parse(&compact).unwrap();
        assert_eq!(back.get("name"), value.get("name"));
        assert_eq!(back.get("f").unwrap().as_f64(), Some(0.35));
        assert_eq!(back.get("ctl").unwrap().as_str(), Some("\u{1}"));
        let pretty = value.to_json_pretty();
        assert!(pretty.contains("\n  \"name\": "));
        assert_eq!(parse(&pretty).unwrap().get("list"), value.get("list"));
        assert_eq!(JsonValue::from(String::from("s")).as_str(), Some("s"));
        assert_eq!(JsonValue::from(1.5).as_f64(), Some(1.5));
    }

    #[test]
    fn a_non_ascii_character_after_a_backslash_is_an_error_not_a_panic() {
        for text in ["\"\\é\"", "\"\\\u{1F600}\"", "{\"a\\é\": 1}"] {
            let r = std::panic::catch_unwind(|| parse(text));
            let e = r.expect("must not panic").unwrap_err();
            assert!(e.to_string().contains("unknown escape"), "{text}: {e}");
        }
    }

    #[test]
    fn a_unicode_escape_takes_exactly_four_hex_digits() {
        for bad in ["\"\\u+041\"", "\"\\u-041\"", "\"\\u 041\"", "\"\\u04\"", "\"\\u04é1\""] {
            assert!(std::panic::catch_unwind(|| parse(bad)).expect("no panic").is_err(), "{bad}");
        }
        assert_eq!(parse("\"\\u0041\\u00e9\"").unwrap(), JsonValue::String("Aé".into()));
    }

    #[test]
    fn a_repeated_key_keeps_the_last_value_at_the_first_place() {
        let v = parse(r#"{"a": 1, "b": 2, "a": 3}"#).unwrap();
        assert_eq!(v.as_object().unwrap(), &[("a".to_string(), JsonValue::Number(3.0)), ("b".to_string(), JsonValue::Number(2.0))]);
        assert_eq!(v.get("a"), Some(&JsonValue::Number(3.0)));
        // A large object (found through a map) behaves the same.
        let mut text = String::from("{");
        for i in 0..100 {
            text.push_str(&format!("\"k{i}\": {i},"));
        }
        text.push_str("\"k5\": -1}");
        let v = parse(&text).unwrap();
        assert_eq!(v.as_object().unwrap().len(), 100);
        assert_eq!(v.get("k5"), Some(&JsonValue::Number(-1.0)));
        assert_eq!(v.as_object().unwrap()[5].0, "k5");
        // An object built by hand with a repeated key: get finds the last.
        let hand = JsonValue::Object(vec![("x".into(), 1.0.into()), ("x".into(), 2.0.into())]);
        assert_eq!(hand.get("x"), Some(&JsonValue::Number(2.0)));
    }
}
