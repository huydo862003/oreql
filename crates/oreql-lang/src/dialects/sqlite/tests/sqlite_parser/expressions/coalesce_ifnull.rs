use super::*;

/* COALESCE */

/// COALESCE function call with three arguments
#[test]
fn coalesce_function() {
  assert_expression!(
    SqliteDialect,
    "COALESCE(a, b, c)",
    r#"(FunctionCall
  (ColumnReference
    (Identifier "COALESCE"))
  (LParen "(")
  (ColumnReference
    (Identifier "a"))
  (Comma ",")
  (ColumnReference
    (Whitespace " ")
    (Identifier "b"))
  (Comma ",")
  (ColumnReference
    (Whitespace " ")
    (Identifier "c"))
  (RParen ")"))"#
  );
}

/* IFNULL */

/// IFNULL function call with two arguments
#[test]
fn ifnull_function() {
  assert_expression!(
    SqliteDialect,
    "IFNULL(a, b)",
    r#"(FunctionCall
  (ColumnReference
    (Identifier "IFNULL"))
  (LParen "(")
  (ColumnReference
    (Identifier "a"))
  (Comma ",")
  (ColumnReference
    (Whitespace " ")
    (Identifier "b"))
  (RParen ")"))"#
  );
}

/* NULLIF */

/// NULLIF function call with two arguments
#[test]
fn nullif_function() {
  assert_expression!(
    SqliteDialect,
    "NULLIF(a, b)",
    r#"(FunctionCall
  (ColumnReference
    (Identifier "NULLIF"))
  (LParen "(")
  (ColumnReference
    (Identifier "a"))
  (Comma ",")
  (ColumnReference
    (Whitespace " ")
    (Identifier "b"))
  (RParen ")"))"#
  );
}

/* IIF */

/// IIF conditional function call with three arguments
#[test]
fn iif_function() {
  assert_expression!(
    SqliteDialect,
    "IIF(a > 0, 'positive', 'negative')",
    r#"(FunctionCall
  (ColumnReference
    (Identifier "IIF"))
  (LParen "(")
  (BinaryExpression
    (ColumnReference
      (Identifier "a"))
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
