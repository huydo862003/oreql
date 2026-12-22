use super::*;

/// Hive DISTRIBUTE BY hash-partitions data across reducers
#[test]
fn hive__select__distribute_by__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT id, dept FROM emp DISTRIBUTE BY dept",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")
      (Comma ",")
      (Whitespace " ")
      (Identifier "dept")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "emp")))
  (DistributeByClause
    (Whitespace " ")
    (KeywordDistributeBy "DISTRIBUTE BY")
    (Whitespace " ")
    (Identifier "dept")))"#
  );
}
