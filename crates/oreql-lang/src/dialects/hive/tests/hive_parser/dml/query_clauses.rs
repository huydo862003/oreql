use super::*;

#[test]
fn hive__select__distribute_by__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT id FROM t DISTRIBUTE BY region",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (DistributeByClause
    (Whitespace " ")
    (KeywordDistributeBy "DISTRIBUTE BY")
    (Whitespace " ")
    (Identifier "region")))"#
  );
}

#[test]
fn hive__select__sort_by__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT id FROM t SORT BY id DESC",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (SortByClause
    (Whitespace " ")
    (KeywordSortBy "SORT BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "id")
      (Whitespace " ")
      (KeywordDesc "DESC"))))"#
  );
}

#[test]
fn hive__select__cluster_by__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT id FROM t CLUSTER BY region",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (ClusterByClause
    (Whitespace " ")
    (KeywordClusterBy "CLUSTER BY")
    (Whitespace " ")
    (Identifier "region")))"#
  );
}

#[test]
fn hive__select__distribute_by_multiple__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT id FROM t DISTRIBUTE BY region, dt",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (DistributeByClause
    (Whitespace " ")
    (KeywordDistributeBy "DISTRIBUTE BY")
    (Whitespace " ")
    (Identifier "region")
    (Comma ",")
    (Whitespace " ")
    (Identifier "dt")))"#
  );
}
