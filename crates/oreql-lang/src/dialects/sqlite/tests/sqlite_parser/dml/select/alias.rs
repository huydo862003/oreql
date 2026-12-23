use super::*;

/// SELECT with column alias using AS keyword
#[test]
fn sqlite__select__column_alias__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT a AS alias FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (AliasExpression
        (Whitespace " ")
        (Identifier "a")
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "alias"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
