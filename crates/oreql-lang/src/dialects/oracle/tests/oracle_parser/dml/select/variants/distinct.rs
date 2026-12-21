use super::*;

#[test]
fn oracle__select__distinct__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT DISTINCT a FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SetQuantifier
      (Whitespace " ")
      (KeywordDistinct "DISTINCT"))
    (SelectExpressionList
      (Whitespace " ")
      (KeywordA "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
