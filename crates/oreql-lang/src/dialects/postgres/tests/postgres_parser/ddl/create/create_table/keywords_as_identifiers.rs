use super::*;

#[test]
fn postgres__create_table__keywords_as_identifiers() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE nowait (cursor INT, work TEXT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (KeywordNowait "nowait"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (KeywordCursor "cursor")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (KeywordWork "work")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT")))
  (RParen ")"))"#
  );
}
