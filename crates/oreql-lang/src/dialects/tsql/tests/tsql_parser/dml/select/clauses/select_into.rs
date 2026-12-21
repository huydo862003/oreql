use super::*;

#[test]
fn tsql__select__into_table__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT a INTO new_t FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (TableExpression
      (Whitespace " ")
      (Identifier "new_t")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
