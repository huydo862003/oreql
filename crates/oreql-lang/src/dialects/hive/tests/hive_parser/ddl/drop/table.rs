use super::*;

#[test]
fn hive__drop_table__basic__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"DROP TABLE t"#,
    r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn hive__drop_table__if_exists__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"DROP TABLE IF EXISTS t"#,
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

#[test]
fn hive__drop_table__purge__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"DROP TABLE IF EXISTS t PURGE"#,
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
  (Identifier "t")
  (Whitespace " ")
  (KeywordPurge "PURGE"))"#
  );
}
