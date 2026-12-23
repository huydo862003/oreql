use super::*;

/* basic drop */

/// DROP TABLE removes a table
#[test]
fn mysql__drop_table__basic__should_parse() {
  assert_tree!(
    MysqlDialect,
    "DROP TABLE t",
    r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

/* if exists */

/// DROP TABLE IF EXISTS with existence guard
#[test]
fn mysql__drop_table__if_exists__should_parse() {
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
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
