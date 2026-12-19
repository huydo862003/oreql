use super::*;

#[test]
fn tsql__expressions__try_cast_and_iif__should_parse() {
  assert_expression!(
    TsqlDialect,
    "TRY_CAST(x AS INT)",
    r#"(TryCastExpression
  (KeywordTryCast "TRY_CAST")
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
