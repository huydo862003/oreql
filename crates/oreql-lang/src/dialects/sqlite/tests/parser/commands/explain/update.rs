use super::*;

/// EXPLAIN wrapping an UPDATE statement
#[test]
fn sqlite__explain__update__should_parse() {
  assert_tree!(
    SqliteDialect,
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
fn sqlite__explain__update__with_where__should_parse() {
  assert_tree!(
    SqliteDialect,
    "EXPLAIN UPDATE t SET a = 1 WHERE id = 1",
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
          (Number "1"))))))"#
  );
}

#[test]
fn sqlite__explain__update__multi_set__should_parse() {
  assert_tree!(
    SqliteDialect,
    "EXPLAIN UPDATE t SET a = 1, b = 2",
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
          (Number "1")))
      (Comma ",")
      (BinaryExpression
        (Whitespace " ")
        (Identifier "b")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (NumberLiteral
          (Whitespace " ")
          (Number "2"))))))"#
  );
}

#[test]
fn sqlite__explain__update__schema_qualified__should_parse() {
  assert_tree!(
    SqliteDialect,
    "EXPLAIN UPDATE main.t SET a = 1",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (UpdateStatement
    (Whitespace " ")
    (KeywordUpdate "UPDATE")
    (TableExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "main")
        (Dot ".")
        (Identifier "t")))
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
