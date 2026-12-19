use super::*;

#[test]
fn sqlite__create_table__keywords_as_identifiers() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE fail (abort INT, each TEXT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (KeywordFail "fail"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (KeywordAbort "abort")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (KeywordEach "each")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT")))
  (RParen ")"))"#
  );
}
