use super::*;

/// Tests that a single quoted string is tokenized as String

#[test]
fn mysql__hex_string_lowercase_prefix__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "x'1A2B'",
    r#"(HexString "x'1A2B'")
(Eof "")"#
  );
}

#[test]
fn mysql__bit_string_lowercase_prefix__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "b'0101'",
    r#"(BitString "b'0101'")
(Eof "")"#
  );
}
