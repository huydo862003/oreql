use super::*;

#[test]
fn oracle__concat__dpipe__should_parse() {
  assert_expression!(
    OracleDialect,
    "'a' || 'b'",
    r#"(StringLiteral
  (String "'a'"))"#
  );
}
