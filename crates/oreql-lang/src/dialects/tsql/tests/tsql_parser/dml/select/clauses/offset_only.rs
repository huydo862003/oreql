use super::*;

#[test]
fn tsql__select__offset_rows_without_fetch__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT id FROM dbo.t ORDER BY id OFFSET 10 ROWS",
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
      (DotExpression
        (Whitespace " ")
        (Identifier "dbo")
        (Dot ".")
        (Identifier "t"))))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "id")))
  (OffsetClause
    (Whitespace " ")
    (KeywordOffset "OFFSET")
    (NumberLiteral
      (Whitespace " ")
      (Number "10"))
    (Whitespace " ")
    (KeywordRows "ROWS")))"#
  );
}
