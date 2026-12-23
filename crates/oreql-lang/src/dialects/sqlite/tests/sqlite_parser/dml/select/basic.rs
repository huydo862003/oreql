use super::*;

/// SELECT with a single literal
#[test]
fn sqlite__select__literal__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT 1",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

/// SELECT with column list from a table
#[test]
fn sqlite__select__columns_from_table__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT a, b FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")
      (Comma ",")
      (Whitespace " ")
      (Identifier "b")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// SELECT with star expression selecting all columns
#[test]
fn sqlite__select__star__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT * FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
