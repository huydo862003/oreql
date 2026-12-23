use super::*;

/// SHOW TABLES
#[test]
fn mysql__show__tables__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SHOW TABLES",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordTables "TABLES"))"#
  );
}

/// SHOW DATABASES
#[test]
fn mysql__show__databases__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SHOW DATABASES",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordDatabases "DATABASES"))"#
  );
}

/// SHOW CREATE TABLE
#[test]
fn mysql__show__create_table__should_parse() {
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

#[test]
fn mysql__show__columns_from__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SHOW COLUMNS FROM t",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordColumns "COLUMNS")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "t")))"#
  );
}

#[test]
fn mysql__show__index_from__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SHOW INDEX FROM t",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "t")))"#
  );
}

#[test]
fn mysql__show__full_tables__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SHOW FULL TABLES FROM mydb",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordFull "FULL")
  (Whitespace " ")
  (KeywordTables "TABLES")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "mydb")))"#
  );
}

#[test]
fn mysql__show__grants_for__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SHOW GRANTS FOR alice",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "GRANTS")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "alice"))"#
  );
}
