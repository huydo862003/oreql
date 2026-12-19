use super::*;

/// SELECT from multiple tables using comma join
#[test]
fn sqlite__select_comma_join() {
  assert_tree!(
    SqliteDialect,
    "SELECT a, b FROM t1, t2",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a"))
    (Comma ",")
    (ColumnReference
      (Whitespace " ")
      (Identifier "b")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t1")))
    (Comma ",")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t2")))))"#
  );
}
