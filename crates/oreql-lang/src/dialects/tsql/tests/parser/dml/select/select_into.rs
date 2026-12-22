use super::*;

/// T-SQL SELECT INTO: creates a new table from query results
#[test]
fn tsql__select__into__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT col INTO new_table FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "col")))
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (TableExpression
      (Whitespace " ")
      (Identifier "new_table")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
