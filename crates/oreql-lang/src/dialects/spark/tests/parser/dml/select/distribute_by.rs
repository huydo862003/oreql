use super::*;

/// Spark DISTRIBUTE BY col - hash-partitions across reducers
#[test]
fn spark__select__distribute_by__should_parse() {
  assert_tree!(
    SparkDialect,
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
