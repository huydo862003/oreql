use super::*;

/* hex blob literal */

/// Hex blob literal x'FF' parsed as blob value
#[test]
fn sqlite__hex__with_hex_blob_literal__should_parse() {
  assert_expression!(
    SqliteDialect,
    "x'FF'",
    r#"(BlobLiteral
  (HexString "x'FF'"))"#
  );
}

/* hex integer literal */

/// Hex integer 0xFF parsed as numeric value
#[test]
fn sqlite__hex__with_hex_integer_literal__should_parse() {
  assert_expression!(
    SqliteDialect,
    "0xFF",
    r#"(NumberLiteral
  (HexString "0xFF"))"#
  );
}

#[test]
fn sqlite__hex_literal__uppercase__should_parse() {
  assert_expression!(
    SqliteDialect,
    "X'DEADBEEF'",
    r#"(BlobLiteral
  (HexString "X'DEADBEEF'"))"#
  );
}
