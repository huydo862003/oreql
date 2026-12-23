use super::*;

#[test]
fn base__single_quoted__basic__should_parse() {
  assert_token_stream!(
    "'hello'",
    r#"(String "'hello'")
(Eof "")"#
  );
}

/// Empty string literal
#[test]
fn base__empty__basic__should_parse() {
  assert_token_stream!(
    "''",
    r#"(String "''")
(Eof "")"#
  );
}

/// String containing spaces
#[test]
fn base__with_spaces__basic__should_parse() {
  assert_token_stream!(
    "'hello world'",
    r#"(String "'hello world'")
(Eof "")"#
  );
}

/// String containing digits
#[test]
fn base__with_numbers__basic__should_parse() {
  assert_token_stream!(
    "'abc123'",
    r#"(String "'abc123'")
(Eof "")"#
  );
}

/// String containing special ASCII characters
#[test]
fn base__with_special_characters__basic__should_parse() {
  assert_token_stream!(
    "'@#$%'",
    r#"(String "'@#$%'")
(Eof "")"#
  );
}

/// Newline inside string is part of the string, not a separate token
#[test]
fn base__with_newline_inside__basic__should_parse() {
  assert_token_stream!(
    "'line1\nline2'",
    r#"(String "'line1\nline2'")
(Eof "")"#
  );
}

/// Tab inside string is part of the string
#[test]
fn base__with_tab_inside__basic__should_parse() {
  assert_token_stream!(
    "'col\there'",
    r#"(String "'col\there'")
(Eof "")"#
  );
}

/// CRLF inside string is part of the string
#[test]
fn base__with_crlf_inside__basic__should_parse() {
  assert_token_stream!(
    "'line1\r\nline2'",
    r#"(String "'line1\r\nline2'")
(Eof "")"#
  );
}

/// Multi-byte UTF-8 characters inside string
#[test]
fn base__unicode_content__basic__should_parse() {
  assert_token_stream!(
    "'caf\u{00e9}'",
    r#"(String "'café'")
(Eof "")"#
  );
}

/// Two consecutive single-quoted strings separated by whitespace are two separate String tokens
#[test]
fn base__consecutive_with_doubled_escape__basic__should_parse() {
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
fn base__doubled_quote_escape__basic__should_parse() {
  assert_token_stream!(
    "'it''s'",
    r#"(String "'it''s'")
(Eof "")"#
  );
}

/// Multiple doubled quotes in a row
#[test]
fn base__multiple_escaped_quotes__basic__should_parse() {
  assert_token_stream!(
    "'it''''s'",
    r#"(String "'it''''s'")
(Eof "")"#
  );
}

/// String starting with doubled quote escape then content
#[test]
fn base__leading_escaped_quote__basic__should_parse() {
  assert_token_stream!(
    "'''abc'",
    r#"(String "'''abc'")
(Eof "")"#
  );
}

/// String containing only escaped quotes
#[test]
fn base__only_escaped_quotes__basic__should_parse() {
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
fn base__backslash_escape_newline__basic__should_parse() {
  let output = tokenize_snapshot::<BackslashEscapeDialect>("'hello\\nworld'");
  assert_eq!(
    output,
    r#"(String "'hello\\nworld'")
(Eof "")"#
  );
}

/// Backslash before single quote prevents string termination
#[test]
fn base__backslash_escaped_quote__basic__should_parse() {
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
fn base__unterminated__should_emit_diagnostic() {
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
fn base__unterminated_with_escape__basic__should_parse() {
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
fn base__backslash_escape_at_eof__basic__should_parse() {
  // In backslash-escape dialect: `'hello\` - backslash consumes itself, peek is None, then EOF
  let output = tokenize_snapshot::<BackslashEscapeDialect>("'hello\\");
  assert!(
    output.starts_with("(String"),
    "expected String token"
  );
}
