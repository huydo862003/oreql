use super::*;

#[test]
fn oracle__create_materialized_view__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE MATERIALIZED VIEW mv AS SELECT * FROM emp",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordMaterialized "MATERIALIZED")
  (Whitespace " ")
  (KeywordView "VIEW")
  (TableReference
    (Whitespace " ")
    (Identifier "mv"))
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (StarExpression
        (Whitespace " ")
        (Star "*")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "emp"))))))"#
  );
}
