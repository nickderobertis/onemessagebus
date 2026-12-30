//! Redaction of credential-shaped values, before anything leaves a producer.
//!
//! Two sources, because neither covers the other. A value this process was
//! handed in a credential-shaped environment variable is a credential whatever
//! it looks like; a value spelled like a host's own token is one whatever it
//! was named. Both tables are the ones the stack's producers already hold, so
//! a consumer that redacts through the bus redacts exactly what it redacts now.

use std::ops::Range;

use serde_json::Value;

/// What a redacted value is replaced with.
pub const REDACTED: &str = "[redacted]";

/// The words an environment variable's name makes it credential-shaped by.
pub const CREDENTIAL_WORDS: &[&str] = &[
    "TOKEN",
    "SECRET",
    "PASSWORD",
    "PASSWD",
    "CREDENTIAL",
    "APIKEY",
    "API_KEY",
    "PRIVATE_KEY",
];

/// The prefixes a value is a credential by, whatever it was named.
pub const CREDENTIAL_PREFIXES: &[&str] = &[
    "ghp_",
    "gho_",
    "ghs_",
    "ghu_",
    "ghr_",
    "github_pat_",
    "AKIA",
];

/// A value under a credential-shaped name shorter than this is not treated as
/// a secret: replacing every `yes` a `TOKEN_ENABLED` variable holds would
/// redact prose rather than credentials.
const MIN_SECRET_LEN: usize = 8;

/// The characters a prefixed token has to carry past its prefix to count as
/// one, so the prefix alone in prose is left alone.
const MIN_PREFIXED_TAIL: usize = 8;

/// The unbroken letters and digits a token run into a word has to carry past
/// its prefix: what `AKIA` is followed by, the shortest of the hosts' tokens.
const MIN_GLUED_TAIL: usize = 16;

const LINE_BREAKS: [char; 2] = ['\r', '\n'];

/// Replaces credential-shaped values with [`REDACTED`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Redactor {
    /// Literal values to replace wherever they appear: each secret whole, and
    /// each line of it, since a diff puts a mark before every line.
    secrets: Vec<String>,
}

impl Redactor {
    /// A redactor that applies only the prefix rule: no literal values.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A redactor holding every value this process's environment carries under
    /// a credential-shaped name — the rule the stack's producers apply — on top
    /// of the prefix rule.
    ///
    /// Read once, here: a redactor is built where an emitter is, and what the
    /// environment held then is what is redacted.
    #[must_use]
    pub fn from_env() -> Self {
        let mut redactor = Self::new();
        for (name, value) in std::env::vars() {
            let upper = name.to_ascii_uppercase();
            if CREDENTIAL_WORDS.iter().any(|word| upper.contains(word)) {
                redactor.add_secret(value);
            }
        }
        redactor
    }

    /// The same redactor, also replacing `secret` wherever it appears, whole or
    /// line by line.
    #[must_use]
    pub fn with_secret(mut self, secret: impl Into<String>) -> Self {
        self.add_secret(secret.into());
        self
    }

    fn add_secret(&mut self, secret: String) {
        for line in secret.split(LINE_BREAKS) {
            self.add_literal(line.trim());
        }
        self.add_literal(&secret);
    }

    fn add_literal(&mut self, literal: &str) {
        if literal.len() >= MIN_SECRET_LEN && !self.secrets.iter().any(|held| held == literal) {
            self.secrets.push(literal.to_owned());
        }
    }

    /// `text` with every credential-shaped value replaced, and as many lines as
    /// it had.
    #[must_use]
    pub fn redact(&self, text: &str) -> String {
        let text = self.redact_secrets(text);
        let mut clean = String::with_capacity(text.len());
        for word in text.split_inclusive(char::is_whitespace) {
            if let Some(rest) = after_leading_token(word) {
                clean.push_str(REDACTED);
                clean.push_str(rest);
            } else {
                redact_within(word, &mut clean);
            }
        }
        clean
    }

    /// Every secret is looked for in the text as it came, and what overlaps is
    /// replaced as one, so no secret hides a part of another.
    fn redact_secrets(&self, text: &str) -> String {
        let mut found: Vec<Range<usize>> = self
            .secrets
            .iter()
            .flat_map(|secret| {
                text.match_indices(secret.as_str())
                    .map(|(start, matched)| start..start + matched.len())
            })
            .collect();
        found.sort_unstable_by_key(|range| range.start);
        found.dedup_by(|next, held| {
            let overlaps = next.start < held.end;
            if overlaps {
                held.end = held.end.max(next.end);
            }
            overlaps
        });
        let mut clean = String::with_capacity(text.len());
        let mut copied = 0;
        for range in found {
            clean.push_str(&text[copied..range.start]);
            for line in text[range.clone()].split_inclusive(LINE_BREAKS) {
                let credential = line.trim_end_matches(LINE_BREAKS);
                if !credential.is_empty() {
                    clean.push_str(REDACTED);
                }
                clean.push_str(&line[credential.len()..]);
            }
            copied = range.end;
        }
        clean.push_str(&text[copied..]);
        clean
    }

    /// `value` with every string in it — however deeply nested — redacted.
    #[must_use]
    pub fn redact_value(&self, value: Value) -> Value {
        match value {
            Value::String(text) => Value::String(self.redact(&text)),
            Value::Array(items) => Value::Array(
                items
                    .into_iter()
                    .map(|item| self.redact_value(item))
                    .collect(),
            ),
            Value::Object(fields) => Value::Object(
                fields
                    .into_iter()
                    .map(|(key, value)| (key, self.redact_value(value)))
                    .collect(),
            ),
            other => other,
        }
    }
}

/// What follows the token `word` starts with, if it starts with one. Such a
/// token runs to the end of the word, whatever marks it holds, less the
/// punctuation that closes it.
fn after_leading_token(word: &str) -> Option<&str> {
    let bare = word.trim_end().trim_end_matches(['"', '\'', ',', ';', ')']);
    let tail = bare.strip_prefix(prefix_of(bare)?)?;
    (tail.len() >= MIN_PREFIXED_TAIL).then(|| &word[bare.len()..])
}

/// Append `word` to `clean`, with every token that begins inside it replaced.
fn redact_within(word: &str, clean: &mut String) {
    let mut copied = 0;
    for (start, _) in word.char_indices() {
        if start < copied {
            continue;
        }
        let Some(prefix) = prefix_of(&word[start..]) else {
            continue;
        };
        let tail = &word[start + prefix.len()..];
        let is_token = if follows_a_mark(&word[..start]) {
            token_tail(tail).len() >= MIN_PREFIXED_TAIL
        } else {
            is_unmistakable(tail)
        };
        if is_token {
            clean.push_str(&word[copied..start]);
            clean.push_str(REDACTED);
            copied = start + prefix.len() + token_tail(tail).len();
        }
    }
    clean.push_str(&word[copied..]);
}

fn prefix_of(text: &str) -> Option<&'static str> {
    CREDENTIAL_PREFIXES
        .iter()
        .copied()
        .find(|prefix| text.starts_with(prefix))
}

/// The part of `text` a token's tail can be. Dots and dashes join the parts of
/// the hosts' longer tokens, and at the end belong to the text around it.
fn token_tail(text: &str) -> &str {
    let end = text
        .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-')))
        .unwrap_or(text.len());
    text[..end].trim_end_matches(['.', '-'])
}

/// Whether `tail` is random enough to be a token's even where its prefix is run
/// into a name: `highs_and_lows` is not, nor is `highs_` before a hex digest. A
/// host may put a number and an underscore before the random part.
fn is_unmistakable(tail: &str) -> bool {
    let tail = tail
        .trim_start_matches(|c: char| c.is_ascii_digit())
        .strip_prefix('_')
        .unwrap_or(tail);
    let end = tail
        .find(|c: char| !c.is_ascii_alphanumeric())
        .unwrap_or(tail.len());
    let run = &tail[..end];
    run.len() >= MIN_GLUED_TAIL
        && run.contains(|c: char| c.is_ascii_uppercase())
        && run.contains(|c: char| c.is_ascii_digit())
}

/// Whether what comes after `before` begins there, rather than carrying on a
/// name `before` ends in.
fn follows_a_mark(before: &str) -> bool {
    !before.ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_') || ends_in_escape(before)
}

/// Whether `before` ends in an escape that is spelled with letters or digits: a
/// backslash one (`\n`, `\x0a`, `\u000a`, `\012`), a percent one (`%3D`), or a
/// terminal colour (`[32m`, and the `[K` that `grep` puts after one).
fn ends_in_escape(before: &str) -> bool {
    let bytes = before.as_bytes();
    let code_after = |mark: &[u8], digits: usize, is_digit: fn(&u8) -> bool| {
        bytes
            .len()
            .checked_sub(digits)
            .map(|at| bytes.split_at(at))
            .is_some_and(|(head, code)| head.ends_with(mark) && code.iter().all(is_digit))
    };
    let colour = || {
        before.strip_suffix(['m', 'K']).is_some_and(|codes| {
            codes
                .trim_end_matches(|c: char| c.is_ascii_digit() || c == ';')
                .ends_with('[')
        })
    };
    matches!(
        bytes,
        [
            ..,
            b'\\',
            b'a' | b'b' | b'e' | b'f' | b'n' | b'r' | b't' | b'v' | b'0'
        ]
    ) || code_after(b"\\x", 2, u8::is_ascii_hexdigit)
        || code_after(b"\\u", 4, u8::is_ascii_hexdigit)
        || code_after(b"\\", 3, |digit| matches!(digit, b'0'..=b'7'))
        || code_after(b"%", 2, u8::is_ascii_hexdigit)
        || colour()
}
