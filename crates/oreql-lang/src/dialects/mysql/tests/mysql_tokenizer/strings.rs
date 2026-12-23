use super::*;

/// Tests that a single quoted string is tokenized as String
#[test]
fn mysql__single_quoted__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "'hello'",
    r#"(String "'hello'")
(Eof "")"#
  );
}

/// Tests that escaped single quotes within a string are handled
#[test]
fn mysql__escaped_single_quote__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "'it''s'",
    r#"(String "'it''s'")
(Eof "")"#
  );
}

/// Tests that hex string literals with lowercase x prefix are tokenized as HexString
#[test]
fn mysql__hex_string_lowercase_prefix__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "x'1A2B'",
    r#"(HexString "x'1A2B'")
(Eof "")"#
  );
}

/// Tests that hex string literals with uppercase X prefix are tokenized as HexString
#[test]
fn mysql__hex_string_uppercase_prefix__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "X'FF'",
    r#"(HexString "X'FF'")
(Eof "")"#
  );
}

/// Tests that bit string literals with lowercase b prefix are tokenized as BitString
#[test]
fn mysql__bit_string_lowercase_prefix__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "b'0101'",
    r#"(BitString "b'0101'")
(Eof "")"#
  );
}

/// Tests that bit string literals with uppercase B prefix are tokenized as BitString
#[test]
fn mysql__bit_string_uppercase_prefix__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "B'1010'",
    r#"(BitString "B'1010'")
(Eof "")"#
  );
}

/// Tests that backslash escapes inside single-quoted strings are handled
#[test]
fn mysql__backslash_escaped_quote__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    r"'it\'s'",
    r#"(String "'it\\'s'")
(Eof "")"#
  );
}

/// Tests that escaped backslashes inside single-quoted strings are handled
#[test]
fn mysql__escaped_backslash__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    r"'a\\b'",
    r#"(String "'a\\\\b'")
(Eof "")"#
  );
}
