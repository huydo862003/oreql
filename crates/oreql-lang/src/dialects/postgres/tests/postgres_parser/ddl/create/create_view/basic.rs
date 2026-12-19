use super::*;

/// CREATE VIEW with a simple SELECT body
#[test]
fn postgres__create_view__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE VIEW v AS SELECT a FROM t",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (TableReference
    (Whitespace " ")
    (Identifier "v"))
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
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
          (Identifier "t"))))))"#
  );
}
