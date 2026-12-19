use super::*;

/* basic drop */

/// DROP TABLE removes a table
#[test]
fn mysql__drop_table() {
  assert_tree!(
    MysqlDialect,
    "DROP TABLE t",
    r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t")))"#
  );
}

/* if exists */

/// DROP TABLE IF EXISTS with existence guard
#[test]
fn mysql__drop_table_if_exists() {
  assert_tree!(
    MysqlDialect,
    "DROP TABLE IF EXISTS t",
    r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (TableReference
    (Whitespace " ")
    (Identifier "t")))"#
  );
}
