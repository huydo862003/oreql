use super::*;

/* IIF */

/// IIF conditional function call with three arguments
#[test]
fn sqlite__iif__with_iif_function__should_parse() {
  assert_expression!(
    SqliteDialect,
    "IIF(a > 0, 'positive', 'negative')",
    r#"(CallExpression
  (Identifier "IIF")
  (LParen "(")
  (BinaryExpression
    (Identifier "a")
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (NumberLiteral
      (Whitespace " ")
      (Number "0")))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'positive'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'negative'"))
  (RParen ")"))"#
  );
}
