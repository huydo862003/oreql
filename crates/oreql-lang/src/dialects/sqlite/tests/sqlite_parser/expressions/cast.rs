use super::*;

/// CAST expression with INTEGER data type
#[test]
fn cast_as_integer() {
  assert_expression!(
    SqliteDialect,
    "CAST(x AS INTEGER)",
    r#"(CastExpression
  (KeywordCast "CAST")
  (LParen "(")
  (ColumnReference
    (Identifier "x"))
  (Whitespace " ")
  (KeywordAs "AS")
  (DataType
    (Whitespace " ")
    (KeywordInt "INTEGER"))
  (RParen ")"))"#
  );
}
