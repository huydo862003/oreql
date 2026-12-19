use super::*;

#[test]
fn postgres__create_materialized_view__with_no_data__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE MATERIALIZED VIEW mv_t AS SELECT id FROM t WITH NO DATA",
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
          (Identifier "t")))))
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (KeywordNo "NO")
  (Whitespace " ")
  (KeywordData "DATA"))"#
  );
}
