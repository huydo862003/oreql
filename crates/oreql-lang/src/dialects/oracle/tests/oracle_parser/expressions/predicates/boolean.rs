use super::*;

#[test]
fn oracle__boolean__true__should_parse() {
  assert_expression!(
    OracleDialect,
    "TRUE",
    r#"(BooleanLiteral
  (KeywordTrue "TRUE"))"#
  );
}
