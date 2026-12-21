use super::*;

/// CREATE VIEW with schema-qualified name places the view in a named schema
#[test]
fn sqlite__create_view_statement__with_schema_qualified_name__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE VIEW main.v AS SELECT 1",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (DotExpression
    (Whitespace " ")
    (Identifier "main")
    (Dot ".")
    (Identifier "v"))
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
