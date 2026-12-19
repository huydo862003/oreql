use super::*;

/// CREATE VIRTUAL TABLE with schema-qualified name
#[test]
fn sqlite__create_virtual_table_statement__with_schema_qualified_name__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE VIRTUAL TABLE main.docs USING fts5(title, content)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordVirtual "VIRTUAL")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "main")
    (Dot ".")
    (Identifier "docs"))
  (UsingProperty
    (Whitespace " ")
    (KeywordUsing "USING")
    (Whitespace " ")
    (Identifier "fts5"))
  (ErrorNode
    (LParen "(")
    (Identifier "title")
    (Comma ",")
    (Whitespace " ")
    (Identifier "content")
    (RParen ")")))"#
  );
}
