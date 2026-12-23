use super::*;

#[test]
fn oracle__drop_table__if_exists__should_parse() {
  assert_tree!(
    OracleDialect,
    "DROP TABLE IF EXISTS emp",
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
  (Identifier "emp"))"#
  );
}

#[test]
fn oracle__drop_table__basic__should_parse() {
  assert_tree!(
    OracleDialect,
    "DROP TABLE t",
    r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
