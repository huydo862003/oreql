use super::*;

/// BigQuery string concatenation with ||
#[test]
fn bigquery__expr__operators__concat__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "first_name || ' ' || last_name",
    r#"(BinaryExpression
  (BinaryExpression
    (Identifier "first_name")
    (Operator
      (Whitespace " ")
      (DPipe "||"))
    (StringLiteral
      (Whitespace " ")
      (String "' '")))
  (Operator
    (Whitespace " ")
    (DPipe "||"))
  (Whitespace " ")
  (Identifier "last_name"))"#
  );
}

/// BigQuery ARRAY<T> || ARRAY<T> array concatenation operator (BinaryExpression with DPipe)
#[test]
fn bigquery__expr__array_concat__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "ARRAY[1, 2] || ARRAY[3, 4]",
    r#"(BinaryExpression
  (ArrayExpression
    (KeywordArray "ARRAY")
    (LBracket "[")
    (NumberLiteral
      (Number "1"))
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "2"))
    (RBracket "]"))
  (Operator
    (Whitespace " ")
    (DPipe "||"))
  (ArrayExpression
    (Whitespace " ")
    (KeywordArray "ARRAY")
    (LBracket "[")
    (NumberLiteral
      (Number "3"))
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "4"))
    (RBracket "]")))"#
  );
}
