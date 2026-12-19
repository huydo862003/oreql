use super::*;

#[test]
fn tsql__expressions__try_cast__should_parse() {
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

#[test]
fn tsql__expressions__convert__should_parse() {
  assert_expression!(
    TsqlDialect,
    "CONVERT(VARCHAR(10), d, 120)",
    r#"(CallExpression
  (Identifier "CONVERT")
  (LParen "(")
  (CallExpression
    (KeywordVarchar "VARCHAR")
    (LParen "(")
    (NumberLiteral
      (Number "10"))
    (RParen ")"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "d")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "120"))
  (RParen ")"))"#
  );
}
