use super::*;

/* integer literal */

/// Integer number literal
#[test]
fn sqlite__numeric__with_integer_literal__should_parse() {
  assert_expression!(
    SqliteDialect,
    "42",
    r#"(NumberLiteral
  (Number "42"))"#
  );
}

/* decimal literal */

/// Decimal number literal
#[test]
fn sqlite__numeric__with_decimal_literal__should_parse() {
  assert_expression!(
    SqliteDialect,
    "3.14",
    r#"(NumberLiteral
  (Number "3.14"))"#
  );
}
