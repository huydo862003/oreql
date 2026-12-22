use super::*;

/// BigQuery backtick-quoted project.dataset.table reference in FROM clause
#[test]
fn bigquery__select__backtick_qualified_ref__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT id FROM `project.dataset.table`",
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
      (Identifier "`project.dataset.table`"))))"#
  );
}
