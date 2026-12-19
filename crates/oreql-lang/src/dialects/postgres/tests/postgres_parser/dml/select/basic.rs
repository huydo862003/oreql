use super::*;

/// Simple SELECT
#[test]
fn postgres__select__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}
