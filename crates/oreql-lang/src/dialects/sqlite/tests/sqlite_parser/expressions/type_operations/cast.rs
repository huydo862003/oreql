use super::*;

/// CAST expression with INTEGER data type
#[test]
fn sqlite__cast_as_integer() {
  assert_expression!(
    SqliteDialect,
    "CAST(x AS INTEGER)",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "x")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordInt "INTEGER")))
  (RParen ")"))"#
  );
}
