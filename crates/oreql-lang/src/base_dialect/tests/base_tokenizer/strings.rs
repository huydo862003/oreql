use super::*;
use crate::types::DelimiterPair;
use oreql_utils::ByteSet;
use std::sync::LazyLock;

/* Regular string literals */

/// Basic single-quoted string
#[test]
fn base__single_quoted() {
  assert_token_stream!(
    "'hello'",
    r#"(String "'hello'")
(Eof "")"#
  );
}

/// Empty string literal
#[test]
fn base__empty() {
  assert_token_stream!(
    "''",
    r#"(String "''")
(Eof "")"#
  );
}

/// String containing spaces
#[test]
fn base__with_spaces() {
  assert_token_stream!(
    "'hello world'",
    r#"(String "'hello world'")
(Eof "")"#
  );
}

/// String containing digits
#[test]
fn base__with_numbers() {
  assert_token_stream!(
    "'abc123'",
    r#"(String "'abc123'")
(Eof "")"#
  );
}

/// String containing special ASCII characters
#[test]
fn base__with_special_characters() {
  assert_token_stream!(
    "'@#$%'",
    r#"(String "'@#$%'")
(Eof "")"#
  );
}

/// Newline inside string is part of the string, not a separate token
#[test]
fn base__with_newline_inside() {
  assert_token_stream!(
    "'line1\nline2'",
    r#"(String "'line1\nline2'")
(Eof "")"#
  );
}

/// Tab inside string is part of the string
#[test]
fn base__with_tab_inside() {
  assert_token_stream!(
    "'col\there'",
    r#"(String "'col\there'")
(Eof "")"#
  );
}

/// CRLF inside string is part of the string
#[test]
fn base__with_crlf_inside() {
  assert_token_stream!(
    "'line1\r\nline2'",
    r#"(String "'line1\r\nline2'")
(Eof "")"#
  );
}

/// Multi-byte UTF-8 characters inside string
#[test]
fn base__unicode_content() {
  assert_token_stream!(
    "'caf\u{00e9}'",
    r#"(String "'café'")
(Eof "")"#
  );
}

/// Two consecutive single-quoted strings separated by whitespace are two separate String tokens
#[test]
fn base__consecutive_with_doubled_escape() {
  assert_token_stream!(
    "'a' 'b'",
    r#"(String "'a'")
(Whitespace " ")
(String "'b'")
(Eof "")"#
  );
}

/* Escape handling (default: doubled quote) */

/// Doubled single quote acts as escape
#[test]
fn base__doubled_quote_escape() {
  assert_token_stream!(
    "'it''s'",
    r#"(String "'it''s'")
(Eof "")"#
  );
}

/// Multiple doubled quotes in a row
#[test]
fn base__multiple_escaped_quotes() {
  assert_token_stream!(
    "'it''''s'",
    r#"(String "'it''''s'")
(Eof "")"#
  );
}

/// String starting with doubled quote escape then content
#[test]
fn base__leading_escaped_quote() {
  assert_token_stream!(
    "'''abc'",
    r#"(String "'''abc'")
(Eof "")"#
  );
}

/// String containing only escaped quotes
#[test]
fn base__only_escaped_quotes() {
  assert_token_stream!(
    "''''",
    r#"(String "''''")
(Eof "")"#
  );
}

/* Backslash escape dialect */

struct BackslashEscapeDialect;
impl DialectParser for BackslashEscapeDialect {
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    static CONFIG: LazyLock<DialectTokenizerConfig<BackslashEscapeDialect>> = LazyLock::new(|| {
      let mut config = DialectTokenizerConfig::default();
      config.string_escape_bytes = ByteSet::new().insert(b'\'').insert(b'\\');
      config
    });
    &CONFIG
  }
  fn parser_config() -> &'static DialectParserConfig<Self> {
    static CONFIG: LazyLock<DialectParserConfig<BackslashEscapeDialect>> =
      LazyLock::new(DialectParserConfig::default);
    &CONFIG
  }
}

/// Backslash before n keeps both bytes in the string
#[test]
fn base__backslash_escape_newline() {
  let output = tokenize_snapshot::<BackslashEscapeDialect>("'hello\\nworld'");
  assert_eq!(
    output,
    r#"(String "'hello\\nworld'")
(Eof "")"#
  );
}

/// Backslash before single quote prevents string termination
#[test]
fn base__backslash_escaped_quote() {
  let output = tokenize_snapshot::<BackslashEscapeDialect>("'it\\'s'");
  assert_eq!(
    output,
    r#"(String "'it\\'s'")
(Eof "")"#
  );
}

/* Unterminated strings */

/// Unterminated string emits diagnostic
#[test]
fn base__unterminated_emits_diagnostic() {
  let (output, diagnostics) = tokenize_and_diagnostic_snapshot::<TestDialect>("'unterminated");
  assert!(
    output.starts_with("(String"),
    "expected String token"
  );
  assert!(
    !diagnostics.is_empty(),
    "expected diagnostic"
  );
}

/// Escape consumes a quote but string still unterminated at EOF
#[test]
fn base__unterminated_with_escape() {
  let (output, diagnostics) = tokenize_and_diagnostic_snapshot::<TestDialect>("'it''s");
  assert!(
    output.starts_with("(String"),
    "expected String token"
  );
  assert!(
    !diagnostics.is_empty(),
    "expected diagnostic for unterminated string"
  );
}

/// Backslash escape at very end of input consumes the backslash, then hits EOF
#[test]
fn base__backslash_escape_at_eof() {
  // In backslash-escape dialect: `'hello\` - backslash consumes itself, peek is None, then EOF
  let output = tokenize_snapshot::<BackslashEscapeDialect>("'hello\\");
  assert!(
    output.starts_with("(String"),
    "expected String token"
  );
}

/* Prefixed strings */

struct PrefixedStringDialect;
impl DialectParser for PrefixedStringDialect {
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    static BIT: &[DelimiterPair] = &[("b'", "'"), ("B'", "'")];
    static HEX: &[DelimiterPair] = &[("x'", "'"), ("X'", "'")];
    static BYTE: &[DelimiterPair] = &[("b'", "'")];
    static RAW: &[DelimiterPair] = &[("r'", "'"), ("R'", "'")];
    static NATIONAL: &[DelimiterPair] = &[("N'", "'"), ("n'", "'")];
    static UNICODE: &[DelimiterPair] = &[("U&'", "'")];
    static HEREDOC: &[DelimiterPair] = &[("$", "$")];

    static CONFIG: LazyLock<DialectTokenizerConfig<PrefixedStringDialect>> = LazyLock::new(|| {
      let mut config = DialectTokenizerConfig::default();
      config.bit_string_delimiters = BIT;
      config.hex_string_delimiters = HEX;
      config.byte_string_delimiters = BYTE;
      config.raw_string_delimiters = RAW;
      config.national_string_delimiters = NATIONAL;
      config.unicode_string_delimiters = UNICODE;
      config.heredoc_delimiters = HEREDOC;
      config.are_escapes_allowed_in_raw_strings = false;
      config
    });
    &CONFIG
  }
  fn parser_config() -> &'static DialectParserConfig<Self> {
    static CONFIG: LazyLock<DialectParserConfig<PrefixedStringDialect>> =
      LazyLock::new(DialectParserConfig::default);
    &CONFIG
  }
}

macro_rules! assert_prefixed {
  ($input:expr, $expected:expr) => {
    let input = $input;
    let expected = $expected;
    let output = tokenize_snapshot::<PrefixedStringDialect>(input);
    assert_eq!(output, expected, "\ninput: {input:?}");
  };
}

/// b'...' and B'...' produce BitString
#[test]
fn base__prefixed_bit_string() {
  assert_prefixed!(
    "b'0101'",
    r#"(BitString "b'0101'")
(Eof "")"#
  );
  assert_prefixed!(
    "B'1100'",
    r#"(BitString "B'1100'")
(Eof "")"#
  );
}

/// x'...' and X'...' produce HexString
#[test]
fn base__prefixed_hex_string() {
  assert_prefixed!(
    "x'FF'",
    r#"(HexString "x'FF'")
(Eof "")"#
  );
  assert_prefixed!(
    "X'00AB'",
    r#"(HexString "X'00AB'")
(Eof "")"#
  );
}

/// N'...' and n'...' produce NationalString
#[test]
fn base__prefixed_national_string() {
  assert_prefixed!(
    "N'hello'",
    r#"(NationalString "N'hello'")
(Eof "")"#
  );
  assert_prefixed!(
    "n'world'",
    r#"(NationalString "n'world'")
(Eof "")"#
  );
}

/// U&'...' produces UnicodeString
#[test]
fn base__prefixed_unicode_string() {
  assert_prefixed!(
    "U&'text'",
    r#"(UnicodeString "U&'text'")
(Eof "")"#
  );
}

/// r'...' and R'...' produce RawString with escapes disabled
#[test]
fn base__prefixed_raw_string() {
  assert_prefixed!(
    "r'no\\escape'",
    r#"(RawString "r'no\\escape'")
(Eof "")"#
  );
  assert_prefixed!(
    "R'path'",
    r#"(RawString "R'path'")
(Eof "")"#
  );
}

/// Empty prefixed bit string
#[test]
fn base__prefixed_empty_bit_string() {
  assert_prefixed!(
    "b''",
    r#"(BitString "b''")
(Eof "")"#
  );
}

/// No matching prefix falls through to identifier
#[test]
fn base__prefixed_no_match_falls_through_to_identifier() {
  assert_prefixed!(
    "count",
    r#"(Identifier "count")
(Eof "")"#
  );
}

/* Dollar-quoted / heredoc strings */

/// Basic empty-tag dollar-quoted string `$$body$$`
#[test]
fn base__dollar_quoted_empty_tag() {
  assert_prefixed!(
    "$$hello world$$",
    r#"(HeredocString "$$hello world$$")
(Eof "")"#
  );
}

/// Tagged dollar-quoted string `$fn$body$fn$`
#[test]
fn base__dollar_quoted_with_tag() {
  assert_prefixed!(
    "$fn$SELECT 1$fn$",
    r#"(HeredocString "$fn$SELECT 1$fn$")
(Eof "")"#
  );
}

/// Empty body dollar-quoted string `$$$$`
#[test]
fn base__dollar_quoted_empty_body() {
  assert_prefixed!(
    "$$$$",
    r#"(HeredocString "$$$$")
(Eof "")"#
  );
}

/// Dollar-quoted string followed by other tokens
#[test]
fn base__dollar_quoted_followed_by_tokens() {
  assert_prefixed!(
    "$$body$$ + 1",
    r#"(HeredocString "$$body$$")
(Whitespace " ")
(Plus "+")
(Whitespace " ")
(Number "1")
(Eof "")"#
  );
}

/// Bare `$` without a valid tag falls back to Variable
#[test]
fn base__dollar_bare_fallback() {
  assert_prefixed!(
    "$ + 1",
    r#"(Variable "$")
(Whitespace " ")
(Plus "+")
(Whitespace " ")
(Number "1")
(Eof "")"#
  );
}

/// Tagged dollar-quoted with underscore in tag
#[test]
fn base__dollar_quoted_underscore_tag() {
  assert_prefixed!(
    "$my_tag$content$my_tag$",
    r#"(HeredocString "$my_tag$content$my_tag$")
(Eof "")"#
  );
}

/* Heredoc with identifier tag validation */

struct HeredocIdentDialect;
impl DialectParser for HeredocIdentDialect {
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    static HEREDOC: &[DelimiterPair] = &[("$", "$")];

    static CONFIG: LazyLock<DialectTokenizerConfig<HeredocIdentDialect>> = LazyLock::new(|| {
      let mut config = DialectTokenizerConfig::default();
      config.heredoc_delimiters = HEREDOC;
      config.heredoc_tag_is_identifier = true;
      config
    });
    &CONFIG
  }
  fn parser_config() -> &'static DialectParserConfig<Self> {
    static CONFIG: LazyLock<DialectParserConfig<HeredocIdentDialect>> =
      LazyLock::new(DialectParserConfig::default);
    &CONFIG
  }
}

macro_rules! assert_heredoc_ident {
  ($input:expr, $expected:expr) => {
    let input = $input;
    let expected = $expected;
    let output = tokenize_snapshot::<HeredocIdentDialect>(input);
    assert_eq!(output, expected, "\ninput: {input:?}");
  };
}

/// Valid identifier tag with tag_is_identifier enabled
#[test]
fn base__heredoc_ident_valid_tag() {
  assert_heredoc_ident!(
    "$abc$body$abc$",
    r#"(HeredocString "$abc$body$abc$")
(Eof "")"#
  );
}

/// Empty tag is valid even with tag_is_identifier
#[test]
fn base__heredoc_ident_empty_tag() {
  assert_heredoc_ident!(
    "$$body$$",
    r#"(HeredocString "$$body$$")
(Eof "")"#
  );
}
