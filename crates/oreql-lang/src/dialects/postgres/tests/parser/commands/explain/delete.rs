use super::*;

/// EXPLAIN with a DELETE statement
#[test]
fn postgres__explain__delete__should_parse() {
  assert_tree!(
    PostgresDialect,
    "EXPLAIN DELETE FROM t",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (DeleteStatement
    (Whitespace " ")
    (KeywordDelete "DELETE")
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}

#[test]
fn postgres__explain__delete_all__should_parse() {
  assert_tree!(
    PostgresDialect,
    "EXPLAIN DELETE FROM t WHERE id > 100",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (DeleteStatement
    (Whitespace " ")
    (KeywordDelete "DELETE")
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
          (Gt ">"))
        (NumberLiteral
          (Whitespace " ")
          (Number "100"))))))"#
  );
}

#[test]
fn postgres__explain__delete_returning__should_parse() {
  assert_tree!(
    PostgresDialect,
    "EXPLAIN DELETE FROM t WHERE id = 1 RETURNING *",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (DeleteStatement
    (Whitespace " ")
    (KeywordDelete "DELETE")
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
          (Number "1"))))
    (ReturningClause
      (Whitespace " ")
      (KeywordReturning "RETURNING")
      (StarExpression
        (Whitespace " ")
        (Star "*")))))"#
  );
}
