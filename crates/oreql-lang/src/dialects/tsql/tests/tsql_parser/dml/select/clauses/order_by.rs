use super::*;

#[test]
fn tsql__select__order_by__basic__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT id, name FROM t ORDER BY name ASC, id DESC",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")
      (Comma ",")
      (Whitespace " ")
      (Identifier "name")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "name")
      (OrderByQualifier
        (Whitespace " ")
        (KeywordAsc "ASC")))
    (Comma ",")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "id")
      (OrderByQualifier
        (Whitespace " ")
        (KeywordDesc "DESC")))))"#
  );
}
