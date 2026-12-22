use super::*;

/// Trino `TRY(expr)` error-suppression function (parses as generic call since TRY is not reserved)
#[test]
fn trino__expr__try_function__should_parse() {
  assert_expression!(
    TrinoDialect,
    "TRY(x / 0)",
    r#"(CallExpression
  (Identifier "TRY")
  (LParen "(")
  (BinaryExpression
    (Identifier "x")
    (Operator
      (Whitespace " ")
      (Slash "/"))
    (NumberLiteral
      (Whitespace " ")
      (Number "0")))
  (RParen ")"))"#
  );
}
