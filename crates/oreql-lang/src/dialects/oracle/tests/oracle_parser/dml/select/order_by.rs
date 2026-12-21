use super::*;

#[test]
fn oracle__select__order_by_desc__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT a FROM t ORDER BY a DESC",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (KeywordA "a")))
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
      (KeywordA "a")
      (OrderByQualifier
        (Whitespace " ")
        (KeywordDesc "DESC")))))"#
  );
}

#[test]
fn oracle__select__order_by_nulls_first__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT a FROM t ORDER BY a NULLS FIRST",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (KeywordA "a")))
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
      (KeywordA "a")
      (OrderByQualifier
        (Whitespace " ")
        (KeywordNulls "NULLS")
        (Whitespace " ")
        (KeywordFirst "FIRST")))))"#
  );
}
