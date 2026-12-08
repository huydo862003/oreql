use super::*;

/* json_extract function */

/// json_extract function call with path argument
#[test]
fn json_extract_function() {
  assert_expression!(
    SqliteDialect,
    "json_extract(data, '$.name')",
    r#"(FunctionCall
  (ColumnReference
    (Identifier "json_extract"))
  (LParen "(")
  (ColumnReference
    (KeywordData "data"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'$.name'"))
  (RParen ")"))"#
  );
}

/* arrow operator */

/// Arrow operator for JSON path extraction
#[test]
fn json_arrow_operator() {
  assert_expression!(
    SqliteDialect,
    "data -> '$.name'",
    r#"(LambdaExpression
  (ColumnReference
    (KeywordData "data"))
  (Whitespace " ")
  (Arrow "->")
  (StringLiteral
    (Whitespace " ")
    (String "'$.name'")))"#
  );
}

/* double arrow operator */

/// Double arrow JSON extraction operator
#[test]
#[ignore]
fn json_double_arrow_operator() {
  assert_expression!(
    SqliteDialect,
    "data ->> '$.name'",
    r#"(BinaryExpression
  (ColumnReference
    (KeywordData "data"))
  (Operator
    (Whitespace " ")
    (DArrow "->>"))
  (StringLiteral
    (Whitespace " ")
    (String "'$.name'")))"#
  );
}
