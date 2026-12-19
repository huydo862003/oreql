use super::*;

#[test]
fn tsql__expressions__try_cast_and_iif__should_parse() {
  assert_expression!(
    TsqlDialect,
    "TRY_CAST(x AS INT)",
    r#"(CallExpression
  (KeywordTryCast "TRY_CAST")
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
