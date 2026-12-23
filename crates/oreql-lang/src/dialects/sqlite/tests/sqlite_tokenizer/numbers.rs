use super::*;

/// Tests that an integer is tokenized as Number
#[test]
fn sqlite__integer__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "42",
    r#"(Number "42")
(Eof "")"#
  );
}

/// Tests that a decimal number is tokenized as Number
#[test]
fn sqlite__decimal__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "3.14",
    r#"(Number "3.14")
(Eof "")"#
  );
}

/// Tests that scientific notation is tokenized as Number
#[test]
fn sqlite__scientific_notation__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "1e10",
    r#"(Number "1e10")
(Eof "")"#
  );
}

/// Tests that hex integer literals are tokenized as HexString
#[test]
fn sqlite__hex_integer__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "0x1A2B",
    r#"(HexString "0x1A2B")
(Eof "")"#
  );
}

/// Tests that hex integer with lowercase prefix is tokenized as HexString
#[test]
fn sqlite__hex_integer_lowercase__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "0xFF",
    r#"(HexString "0xFF")
(Eof "")"#
  );
}
