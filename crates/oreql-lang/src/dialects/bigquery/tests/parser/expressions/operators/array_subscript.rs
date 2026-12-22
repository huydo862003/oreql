use super::*;

/// BigQuery arr[OFFSET(0)] offset-based array subscript
#[test]
fn bigquery__array_offset__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "arr[OFFSET(0)]",
    r#"(SubscriptExpression
  (Identifier "arr")
  (LBracket "[")
  (CallExpression
    (KeywordOffset "OFFSET")
    (LParen "(")
    (NumberLiteral
      (Number "0"))
    (RParen ")"))
  (RBracket "]"))"#
  );
}

/// BigQuery arr[ORDINAL(1)] 1-based array subscript
#[test]
fn bigquery__array_ordinal__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "arr[ORDINAL(1)]",
    r#"(SubscriptExpression
  (Identifier "arr")
  (LBracket "[")
  (CallExpression
    (Identifier "ORDINAL")
    (LParen "(")
    (NumberLiteral
      (Number "1"))
    (RParen ")"))
  (RBracket "]"))"#
  );
}

/// BigQuery arr[SAFE_OFFSET(0)] safe (null not error) offset subscript
#[test]
fn bigquery__array_safe_offset__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "arr[SAFE_OFFSET(0)]",
    r#"(SubscriptExpression
  (Identifier "arr")
  (LBracket "[")
  (CallExpression
    (Identifier "SAFE_OFFSET")
    (LParen "(")
    (NumberLiteral
      (Number "0"))
    (RParen ")"))
  (RBracket "]"))"#
  );
}

/// BigQuery ARRAY_SLICE(arr, 1, 3) array slicing
#[test]
fn bigquery__array_slice__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "ARRAY_SLICE(arr, 1, 3)",
    r#"(CallExpression
  (Identifier "ARRAY_SLICE")
  (LParen "(")
  (Identifier "arr")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "3"))
  (RParen ")"))"#
  );
}
