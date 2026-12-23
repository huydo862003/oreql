use super::*;

/// NATURAL JOIN with no condition
#[test]
fn postgres__select__natural_join__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a FROM t NATURAL JOIN s",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (Whitespace " ")
        (Identifier "t"))
      (Whitespace " ")
      (KeywordNatural "NATURAL")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (Whitespace " ")
        (Identifier "s")))))"#
  );
}
