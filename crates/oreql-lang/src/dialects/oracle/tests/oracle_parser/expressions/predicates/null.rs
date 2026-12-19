use super::*;

#[test]
fn oracle__null__literal__should_parse() {
  assert_expression!(
    OracleDialect,
    "NULL",
    r#"(NullLiteral
  (KeywordNull "NULL"))"#
  );
}
