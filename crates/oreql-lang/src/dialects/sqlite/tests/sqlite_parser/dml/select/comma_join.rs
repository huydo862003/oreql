use super::*;

/// SELECT from multiple tables using comma join
#[test]
fn sqlite__select__comma_join__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT a, b FROM t1, t2",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")
      (Comma ",")
      (Whitespace " ")
      (Identifier "b")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t1"))
    (Comma ",")
    (TableExpression
      (Whitespace " ")
      (Identifier "t2"))))"#
  );
}
