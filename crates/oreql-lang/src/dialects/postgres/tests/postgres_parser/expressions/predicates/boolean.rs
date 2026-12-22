use super::*;

/// Boolean AND
#[test]
fn postgres__boolean__and__should_parse() {
  assert_expression!(
    PostgresDialect,
    "a AND b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (KeywordAnd "AND"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

/// Boolean OR
#[test]
fn postgres__boolean__or__should_parse() {
  assert_expression!(
    PostgresDialect,
    "a OR b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (KeywordOr "OR"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

/// EXISTS subquery expression
#[test]
fn postgres__boolean__exists__should_parse() {
  assert_expression!(
    PostgresDialect,
    "EXISTS (SELECT 1 FROM t)",
    r#"(ExistsExpression
  (KeywordExists "EXISTS")
  (SubqueryExpression
    (Whitespace " ")
    (LParen "(")
    (SelectStatement
      (SelectClause
        (KeywordSelect "SELECT")
        (SelectExpressionList
          (NumberLiteral
            (Whitespace " ")
            (Number "1"))))
      (FromClause
        (Whitespace " ")
        (KeywordFrom "FROM")
        (TableExpression
          (Whitespace " ")
          (Identifier "t"))))
    (RParen ")")))"#
  );
}

/// TRUE literal
#[test]
fn postgres__boolean__true_literal__should_parse() {
  assert_expression!(
    PostgresDialect,
    "TRUE",
    r#"(BooleanLiteral
  (KeywordTrue "TRUE"))"#
  );
}

/// FALSE literal
#[test]
fn postgres__boolean__false_literal__should_parse() {
  assert_expression!(
    PostgresDialect,
    "FALSE",
    r#"(BooleanLiteral
  (KeywordFalse "FALSE"))"#
  );
}

#[test]
fn postgres__expression__not_exists__should_parse() {
  assert_expression!(
    PostgresDialect,
    "NOT EXISTS (SELECT 1 FROM t WHERE id = 1)",
    r#"(UnaryExpression
  (Operator
    (KeywordNot "NOT"))
  (ExistsExpression
    (Whitespace " ")
    (KeywordExists "EXISTS")
    (SubqueryExpression
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
        (SelectClause
          (KeywordSelect "SELECT")
          (SelectExpressionList
            (NumberLiteral
              (Whitespace " ")
              (Number "1"))))
        (FromClause
          (Whitespace " ")
          (KeywordFrom "FROM")
          (TableExpression
            (Whitespace " ")
            (Identifier "t")))
        (WhereClause
          (Whitespace " ")
          (KeywordWhere "WHERE")
          (BinaryExpression
            (Whitespace " ")
            (Identifier "id")
            (Operator
              (Whitespace " ")
              (Eq "="))
            (NumberLiteral
              (Whitespace " ")
              (Number "1")))))
      (RParen ")"))))"#
  );
}
