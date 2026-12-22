use super::*;

/// ORDER BY with DESC NULLS LAST combined
#[test]
fn postgres__select__order_by_desc_nulls_last__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a FROM t ORDER BY a DESC NULLS LAST",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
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
      (Identifier "a")
      (OrderByQualifier
        (Whitespace " ")
        (KeywordDesc "DESC")
        (Whitespace " ")
        (KeywordNulls "NULLS")
        (Whitespace " ")
        (KeywordLast "LAST")))))"#
  );
}
