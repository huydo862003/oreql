use super::*;

#[test]
fn oracle__cast__basic__should_parse() {
  assert_expression!(
    OracleDialect,
    "CAST(x AS INT)",
    r#"(CastExpression
  (KeywordCast "CAST")
  (LParen "(")
  (Identifier "x")
  (Whitespace " ")
  (KeywordAs "AS")
  (DataType
    (Whitespace " ")
    (KeywordInt "INT"))
  (RParen ")"))"#
  );
}
