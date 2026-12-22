use super::*;

/// MySQL `SHOW TABLES`: list tables in current database
#[test]
fn mysql__show_tables__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SHOW TABLES",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordTables "TABLES"))"#
  );
}

/// MySQL `SHOW DATABASES`: list all databases
#[test]
fn mysql__show_databases__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SHOW DATABASES",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordDatabases "DATABASES"))"#
  );
}

/// MySQL `SHOW COLUMNS FROM t`: list column definitions
#[test]
fn mysql__show_columns_from__should_parse() {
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

/// MySQL `SHOW STATUS`: show server status variables
#[test]
fn mysql__show_status__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SHOW STATUS",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordStatus "STATUS"))"#
  );
}

/// MySQL `SHOW VARIABLES`: show system variables
#[test]
fn mysql__show_variables__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SHOW VARIABLES",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordVariables "VARIABLES"))"#
  );
}

/// MySQL `SHOW PROCESSLIST`: show running connections
#[test]
fn mysql__show_processlist__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SHOW PROCESSLIST",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordProcesslist "PROCESSLIST"))"#
  );
}

/// MySQL `SHOW CREATE TABLE t`: show CREATE TABLE statement for a table
#[test]
fn mysql__show_create_table__should_parse() {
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

/// MySQL `SHOW GRANTS FOR user`: show grants for a user
#[test]
fn mysql__show_grants_for__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SHOW GRANTS FOR user",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordGrants "GRANTS")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (KeywordUser "user"))"#
  );
}

/// MySQL `SHOW INDEX FROM t`: show index information for a table
#[test]
fn mysql__show_index_from__should_parse() {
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

/// MySQL `USE mydb`: switch current database
#[test]
fn mysql__use_database__should_parse() {
  assert_tree!(
    MysqlDialect,
    "USE mydb",
    r#"(UseStatement
  (KeywordUse "USE")
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}

/// MySQL `CHECKSUM TABLE t`: compute checksum of a table
#[test]
fn mysql__checksum_table__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CHECKSUM TABLE t",
    r#"(ChecksumTableStatement
  (KeywordChecksum "CHECKSUM")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
