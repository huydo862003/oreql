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
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

/// SHOW STATUS with LIKE filter
#[test]
fn mysql__show__status_like__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SHOW STATUS LIKE 'Threads%'",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "STATUS")
  (Whitespace " ")
  (KeywordLike "LIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'Threads%'")))"#
  );
}

/// SHOW VARIABLES with LIKE filter
#[test]
fn mysql__show__variables_like__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SHOW VARIABLES LIKE 'max_%'",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "VARIABLES")
  (Whitespace " ")
  (KeywordLike "LIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'max_%'")))"#
  );
}

/// SHOW PROCESSLIST
#[test]
fn mysql__show__processlist__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SHOW PROCESSLIST",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "PROCESSLIST"))"#
  );
}
