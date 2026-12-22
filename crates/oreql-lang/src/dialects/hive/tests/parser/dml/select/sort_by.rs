use super::*;

/// Hive SORT BY sorts data within each reducer partition
#[test]
fn hive__select__sort_by__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT id FROM t SORT BY id DESC",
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
      (Identifier "id")
      (Whitespace " ")
      (KeywordDesc "DESC"))))"#
  );
}
