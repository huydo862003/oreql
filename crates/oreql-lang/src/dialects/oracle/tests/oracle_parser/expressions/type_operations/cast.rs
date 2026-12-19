use super::*;

#[test]
fn oracle__cast__basic__should_parse() {
  assert_expression!(
    OracleDialect,
    "CAST(x AS INT)",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "x")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")"))"#
  );
}
