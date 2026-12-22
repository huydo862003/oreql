use super::*;

#[test]
fn spark__select__sort_by_no_direction__should_parse() {
  assert_tree!(
    SparkDialect,
    "SELECT id FROM t SORT BY id",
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
      (Identifier "id"))))"#
  );
}
