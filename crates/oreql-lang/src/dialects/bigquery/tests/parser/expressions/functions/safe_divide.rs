use super::*;

/// BigQuery `SAFE.DIVIDE(a, b)` safe division using dot-call notation
#[test]
fn bigquery__expr__functions__safe_divide__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "SAFE.DIVIDE(x, y)",
    r#"(CallExpression
  (DotExpression
    (Identifier "SAFE")
    (Dot ".")
    (Identifier "DIVIDE"))
  (LParen "(")
  (Identifier "x")
  (Comma ",")
  (Whitespace " ")
  (Identifier "y")
  (RParen ")"))"#
  );
}

/// BigQuery SAFE_DIVIDE(a, b): null-safe division as plain function identifier
#[test]
fn bigquery__expr__safe_divide_plain__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT SAFE_DIVIDE(a, b) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "SAFE_DIVIDE")
        (LParen "(")
        (Identifier "a")
        (Comma ",")
        (Whitespace " ")
        (Identifier "b")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
