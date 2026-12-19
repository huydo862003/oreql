use super::*;

/// SELECT with qualified star expression selecting all columns from a table
#[test]
fn sqlite__select_qualified_star() {
  assert_tree!(
    SqliteDialect,
    "SELECT t.* FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (QualifiedStarExpression
      (Whitespace " ")
      (Identifier "t")
      (Dot ".")
      (Star "*")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}

/// SELECT with column alias using AS keyword
#[test]
fn sqlite__select_column_alias() {
  assert_tree!(
    SqliteDialect,
    "SELECT a AS alias FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (AliasExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "a"))
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (Identifier "alias")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}
