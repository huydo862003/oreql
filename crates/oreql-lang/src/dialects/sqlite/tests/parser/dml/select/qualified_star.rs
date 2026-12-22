use super::*;

/// SELECT with qualified star expression selecting all columns from a table
#[test]
fn sqlite__select__qualified_star__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT t.* FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (QualifiedStarExpression
        (Whitespace " ")
        (Identifier "t")
        (Dot ".")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
