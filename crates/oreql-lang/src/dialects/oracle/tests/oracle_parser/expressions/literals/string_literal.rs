use super::*;

#[test]
fn oracle__number_literal__basic__should_parse() {
  assert_expression!(
    OracleDialect,
    "42",
    r#"(NumberLiteral
  (Number "42"))"#
  );
}

#[test]
fn oracle__float_literal__basic__should_parse() {
  assert_expression!(
    OracleDialect,
    "3.14",
    r#"(NumberLiteral
  (Number "3.14"))"#
  );
}

#[test]
fn oracle__string_literal__basic__should_parse() {
  assert_expression!(
    OracleDialect,
    "'hello'",
    r#"(StringLiteral
  (String "'hello'"))"#
  );
}
