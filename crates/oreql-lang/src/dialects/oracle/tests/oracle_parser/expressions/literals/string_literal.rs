use super::*;

#[test]
fn oracle__string_literal__should_parse() {
  assert_expression!(
    OracleDialect,
    "'hello'",
    r#"(StringLiteral
  (String "'hello'"))"#
  );
}
