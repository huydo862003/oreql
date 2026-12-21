use super::*;

/// CREATE TEMPORARY VIEW (Postgres supports TEMP and TEMPORARY keywords)
#[test]
fn postgres__create_view__temporary__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TEMP VIEW v AS SELECT 1",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTemporary "TEMP")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}
