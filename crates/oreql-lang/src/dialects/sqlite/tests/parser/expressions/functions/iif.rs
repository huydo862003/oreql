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

#[test]
fn sqlite__expr__iif__string__should_parse() {
  assert_expression!(
    SqliteDialect,
    "IIF(active, 'yes', 'no')",
    r#"(CallExpression
  (Identifier "IIF")
  (LParen "(")
  (Identifier "active")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'yes'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'no'"))
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__expr__iif__nested__should_parse() {
  assert_expression!(
    SqliteDialect,
    "IIF(a > 0, IIF(b > 0, 1, 2), 0)",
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
  (CallExpression
    (Whitespace " ")
    (Identifier "IIF")
    (LParen "(")
    (BinaryExpression
      (Identifier "b")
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
      (Number "2"))
    (RParen ")"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__expr__iif__null__should_parse() {
  assert_expression!(
    SqliteDialect,
    "IIF(a IS NULL, 0, a)",
    r#"(CallExpression
  (Identifier "IIF")
  (LParen "(")
  (IsExpression
    (Identifier "a")
    (Whitespace " ")
    (KeywordIs "IS")
    (NullLiteral
      (Whitespace " ")
      (KeywordNull "NULL")))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "a")
  (RParen ")"))"#
  );
}
