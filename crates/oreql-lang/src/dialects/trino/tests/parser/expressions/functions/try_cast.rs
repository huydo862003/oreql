use super::*;

/// Trino TRY_CAST returns NULL on failure instead of error
#[test]
fn trino__expr__functions__try_cast__should_parse() {
  assert_expression!(
    TrinoDialect,
    "TRY_CAST(x AS BIGINT)",
    r#"(CallExpression
  (KeywordTryCast "TRY_CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "x")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordBigint "BIGINT")))
  (RParen ")"))"#
  );
}
