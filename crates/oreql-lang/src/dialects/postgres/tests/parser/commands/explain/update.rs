use super::*;

/// EXPLAIN with an UPDATE statement
#[test]
fn postgres__explain__update__should_parse() {
  assert_tree!(
    PostgresDialect,
    "EXPLAIN UPDATE t SET a = 1",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (UpdateStatement
    (Whitespace " ")
    (KeywordUpdate "UPDATE")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))
    (SetClause
      (Whitespace " ")
      (KeywordSet "SET")
      (BinaryExpression
        (Whitespace " ")
        (Identifier "a")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}

#[test]
fn postgres__explain__update_returning__should_parse() {
  assert_tree!(
    PostgresDialect,
    "EXPLAIN UPDATE t SET a = 1 WHERE id = 1 RETURNING *",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (UpdateStatement
    (Whitespace " ")
    (KeywordUpdate "UPDATE")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))
    (SetClause
      (Whitespace " ")
      (KeywordSet "SET")
      (BinaryExpression
        (Whitespace " ")
        (Identifier "a")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))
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
