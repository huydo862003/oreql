use super::*;

#[test]
fn oracle__is_null__basic__should_parse() {
  assert_expression!(
    OracleDialect,
    "x IS NULL",
    r#"(IsExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordIs "IS")
  (NullLiteral
    (Whitespace " ")
    (KeywordNull "NULL")))"#
  );
}
