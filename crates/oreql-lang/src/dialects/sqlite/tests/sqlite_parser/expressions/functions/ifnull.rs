use super::*;

/* IFNULL */

/// IFNULL function call with two arguments
#[test]
fn sqlite__ifnull__with_ifnull_function__should_parse() {
  assert_expression!(
    SqliteDialect,
    "IFNULL(a, b)",
    r#"(CallExpression
  (Identifier "IFNULL")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}

/* NULLIF */

/// NULLIF function call with two arguments
#[test]
fn sqlite__ifnull__with_nullif_function__should_parse() {
  assert_expression!(
    SqliteDialect,
    "NULLIF(a, b)",
    r#"(CallExpression
  (Identifier "NULLIF")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__ifnull__basic__should_parse() {
  assert_expression!(
    SqliteDialect,
    "IFNULL(a, 0)",
    r#"(CallExpression
  (Identifier "IFNULL")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}
#[test]
fn sqlite__iif__basic__should_parse() {
  assert_expression!(
    SqliteDialect,
    "IIF(a > 0, 1, 0)",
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
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}
