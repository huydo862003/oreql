use super::*;

/// IS NULL on expression
#[test]
fn tsql__predicates__is_null__expression__should_parse() {
  assert_expression!(
    TsqlDialect,
    "NULLIF(a, b) IS NULL",
    r#"(IsExpression
  (CallExpression
    (Identifier "NULLIF")
    (LParen "(")
    (Identifier "a")
    (Comma ",")
    (Whitespace " ")
    (Identifier "b")
    (RParen ")"))
  (Whitespace " ")
  (KeywordIs "IS")
  (NullLiteral
    (Whitespace " ")
    (KeywordNull "NULL")))"#
  );
}

/// IS NULL combined with AND
#[test]
fn tsql__predicates__is_null__combined_and__should_parse() {
  assert_expression!(
    TsqlDialect,
    "a IS NULL AND b IS NOT NULL",
    r#"(BinaryExpression
  (IsExpression
    (Identifier "a")
    (Whitespace " ")
    (KeywordIs "IS")
    (NullLiteral
      (Whitespace " ")
      (KeywordNull "NULL")))
  (Operator
    (Whitespace " ")
    (KeywordAnd "AND"))
  (IsExpression
    (Whitespace " ")
    (Identifier "b")
    (Whitespace " ")
    (KeywordIs "IS")
    (Whitespace " ")
    (KeywordNot "NOT")
    (NullLiteral
      (Whitespace " ")
      (KeywordNull "NULL"))))"#
  );
}
