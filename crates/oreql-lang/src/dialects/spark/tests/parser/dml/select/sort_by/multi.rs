use super::*;

#[test]
fn spark__select__sort_by_multi__should_parse() {
  assert_tree!(
    SparkDialect,
    "SELECT id FROM t SORT BY name ASC, id DESC",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (SortByClause
    (Whitespace " ")
    (KeywordSortBy "SORT BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "name")
      (Whitespace " ")
      (KeywordAsc "ASC"))
    (Comma ",")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "id")
      (Whitespace " ")
      (KeywordDesc "DESC"))))"#
  );
}
