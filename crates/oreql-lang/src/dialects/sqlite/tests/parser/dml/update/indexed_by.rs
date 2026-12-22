use super::*;

/// UPDATE with INDEXED BY hints the query planner to use a specific index
#[test]
fn sqlite__update__indexed_by__should_parse() {
  assert_tree!(
    SqliteDialect,
    "UPDATE t INDEXED BY idx SET a = 1 WHERE a > 0",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TableExpression
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordIndexedBy "INDEXED BY")
  (Whitespace " ")
  (Identifier "idx")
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
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0")))))"#
  );
}

#[test]
fn sqlite__update__indexed_by__not_indexed__should_parse() {
  assert_tree!(
    SqliteDialect,
    "UPDATE t NOT INDEXED SET a = 1",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TableExpression
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordNotIndexed "NOT INDEXED")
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
        (Number "1")))))"#
  );
}

#[test]
fn sqlite__update__indexed_by__returning__should_parse() {
  assert_tree!(
    SqliteDialect,
    "UPDATE t INDEXED BY idx SET a = 1 RETURNING *",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TableExpression
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordIndexedBy "INDEXED BY")
  (Whitespace " ")
  (Identifier "idx")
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
  (ReturningClause
    (Whitespace " ")
    (KeywordReturning "RETURNING")
    (StarExpression
      (Whitespace " ")
      (Star "*"))))"#
  );
}
