use super::*;

/// Keywords fail, abort, each usable as table and column names in CREATE TABLE
#[test]
fn mysql__create_table__keywords_as_identifiers() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE fail (abort INT, each TEXT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "fail"))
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
