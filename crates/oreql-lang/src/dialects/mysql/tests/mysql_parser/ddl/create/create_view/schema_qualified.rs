use super::*;

/// CREATE VIEW with schema-qualified name
#[test]
fn mysql__create_view__schema_qualified() {
  assert_tree!(
    MysqlDialect,
    "CREATE VIEW mydb.v AS SELECT 1",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (TableReference
    (Whitespace " ")
    (Identifier "mydb")
    (Dot ".")
    (Identifier "v"))
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}
