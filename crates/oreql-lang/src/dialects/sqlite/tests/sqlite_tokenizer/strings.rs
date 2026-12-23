use super::*;

/// Tests that a single quoted string is tokenized as String
#[test]
fn sqlite__single_quoted__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "'hello'",
    r#"(String "'hello'")
(Eof "")"#
  );
}

/// Tests that escaped single quotes within a string are handled
#[test]
fn sqlite__escaped_single_quote__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "'it''s'",
    r#"(String "'it''s'")
(Eof "")"#
  );
}

/// Tests that hex string literals with lowercase x prefix are tokenized as HexString
#[test]
fn sqlite__hex_string_lowercase_prefix__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "x'1A2B'",
    r#"(HexString "x'1A2B'")
(Eof "")"#
  );
}

/// Tests that hex string literals with uppercase X prefix are tokenized as HexString
#[test]
fn sqlite__hex_string_uppercase_prefix__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "X'FF'",
    r#"(HexString "X'FF'")
(Eof "")"#
  );
}
