use super::*;

/// Tests that a single quoted string is tokenized as String
#[test]
fn single_quoted() {
  assert_token_stream!(
    SqliteDialect,
    "'hello'",
    r#"(String "'hello'")
(Eof "")"#
  );
}

/// Tests that escaped single quotes within a string are handled
#[test]
fn escaped_single_quote() {
  assert_token_stream!(
    SqliteDialect,
    "'it''s'",
    r#"(String "'it''s'")
(Eof "")"#
  );
}

/// Tests that hex string literals with lowercase x prefix are tokenized as HexString
#[test]
fn hex_string_lowercase_prefix() {
  assert_token_stream!(
    SqliteDialect,
    "x'1A2B'",
    r#"(HexString "x'1A2B'")
(Eof "")"#
  );
}

/// Tests that hex string literals with uppercase X prefix are tokenized as HexString
#[test]
fn hex_string_uppercase_prefix() {
  assert_token_stream!(
    SqliteDialect,
    "X'FF'",
    r#"(HexString "X'FF'")
(Eof "")"#
  );
}
