use super::*;

/// IN expression with a list of values
#[test]
fn in_list_expression() {
  assert_expression!(
    SqliteDialect,
    "x IN (1, 2, 3)",
    r#"(InExpression
  (ColumnReference
    (Identifier "x"))
  (Whitespace " ")
  (KeywordIn "IN")
  (Whitespace " ")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "3"))
  (RParen ")"))"#
  );
}

/// NOT IN expression with a list of values
#[test]
fn not_in_list_expression() {
  assert_expression!(
    SqliteDialect,
    "x NOT IN (1, 2, 3)",
    r#"(InExpression
  (ColumnReference
    (Identifier "x"))
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordIn "IN")
  (Whitespace " ")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "3"))
  (RParen ")"))"#
  );
}
