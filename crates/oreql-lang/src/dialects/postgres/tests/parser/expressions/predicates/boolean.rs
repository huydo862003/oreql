use super::*;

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

#[test]
fn postgres__boolean__true_literal__should_parse() {
  assert_expression!(
    PostgresDialect,
    "TRUE",
    r#"(BooleanLiteral
  (KeywordTrue "TRUE"))"#
  );
}

#[test]
fn postgres__not_exists__basic__should_parse() {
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

/// IS NOT TRUE: distinct AST from IS NOT NULL (uses BooleanLiteral)
#[test]
fn postgres__is_boolean__is_not_true__should_parse() {
  assert_expression!(
    PostgresDialect,
    "x IS NOT TRUE",
    r#"(IsExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordNot "NOT")
  (BooleanLiteral
    (Whitespace " ")
    (KeywordTrue "TRUE")))"#
  );
}

/// IS TRUE: distinct AST from IS NOT NULL (BooleanLiteral without NOT)
#[test]
fn postgres__is_boolean__is_true__should_parse() {
  assert_expression!(
    PostgresDialect,
    "x IS TRUE",
    r#"(IsExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordIs "IS")
  (BooleanLiteral
    (Whitespace " ")
    (KeywordTrue "TRUE")))"#
  );
}
