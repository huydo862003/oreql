use super::*;

/// SHOW TABLES
#[test]
fn mysql__show__tables() {
  assert_tree!(
    MysqlDialect,
    "SHOW TABLES",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "TABLES"))"#
  );
}

/// SHOW DATABASES
#[test]
fn mysql__show__databases() {
  assert_tree!(
    MysqlDialect,
    "SHOW DATABASES",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "DATABASES"))"#
  );
}

/// SHOW CREATE TABLE
#[test]
fn mysql__show__create_table() {
  assert_tree!(
    MysqlDialect,
    "SHOW CREATE TABLE t",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t")))"#
  );
}
