use super::*;

#[test]
fn oracle__select__from_alias__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT a FROM t alias",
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
      (TableAliasExpression
        (Whitespace " ")
        (Identifier "t")
        (Whitespace " ")
        (Identifier "alias")))))"#
  );
}

/// SELECT from DUAL (Oracle pseudo-table)
#[test]
fn oracle__select__from_dual__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT 1 FROM DUAL",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "DUAL"))))"#
  );
}
