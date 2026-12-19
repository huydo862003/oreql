use super::*;

#[test]
fn oracle__create_materialized_view__refresh_fast_on_commit__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE MATERIALIZED VIEW mv_t REFRESH FAST ON COMMIT AS SELECT id FROM t",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordMaterialized "MATERIALIZED")
  (Whitespace " ")
  (KeywordView "VIEW")
  (TableReference
    (Whitespace " ")
    (Identifier "mv_t"))
  (Whitespace " ")
  (KeywordRefresh "REFRESH")
  (Whitespace " ")
  (Identifier "FAST")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordCommit "COMMIT")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (ColumnReference
        (Whitespace " ")
        (Identifier "id")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "t"))))))"#
  );
}
