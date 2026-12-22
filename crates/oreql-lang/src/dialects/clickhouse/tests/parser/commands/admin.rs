use super::*;

/// SHOW TABLES FROM mydb: list tables in a specific database
#[test]
fn clickhouse__show_tables_from__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SHOW TABLES FROM mydb",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "TABLES")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "mydb")))"#
  );
}

/// SHOW DATABASES: list all databases
#[test]
fn clickhouse__show_databases__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SHOW DATABASES",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "DATABASES"))"#
  );
}

/// SHOW PROCESSLIST: list running queries
#[test]
fn clickhouse__show_processlist__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SHOW PROCESSLIST",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "PROCESSLIST"))"#
  );
}

/// Clickhouse `USE mydb`: switch current database
#[test]
fn clickhouse__use_database__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "USE mydb",
    r#"(UseStatement
  (KeywordUse "USE")
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}

/// DROP DATABASE IF EXISTS mydb: drop a database with guard clause
#[test]
fn clickhouse__drop_database_if_exists__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "DROP DATABASE IF EXISTS mydb",
    r#"(DropDatabaseStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}

/// CREATE DATABASE mydb: basic database creation
#[test]
fn clickhouse__create_database__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE DATABASE mydb",
    r#"(CreateDatabaseStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}

/// ClickHouse `CREATE DATABASE mydb ENGINE = Memory`: create database with engine
#[test]
fn clickhouse__create_database_engine__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE DATABASE mydb ENGINE = Memory",
    r#"(CreateDatabaseStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "mydb")
  (EngineProperty
    (Whitespace " ")
    (KeywordEngine "ENGINE")
    (Whitespace " ")
    (Eq "=")
    (Whitespace " ")
    (Identifier "Memory")))"#
  );
}

/// ALTER TABLE t ADD COLUMN c String: add a column
#[test]
fn clickhouse__alter_table_add_column__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t ADD COLUMN c String",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAddColumnClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "c")
      (DataType
        (Whitespace " ")
        (KeywordString "String")))))"#
  );
}

/// ALTER TABLE t DROP COLUMN c: drop a column
#[test]
fn clickhouse__alter_table_drop_column__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t DROP COLUMN c",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableDropColumnClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "c")))"#
  );
}

/// ALTER TABLE t MODIFY COLUMN c Int32: modify a column type
#[test]
fn clickhouse__alter_table_modify_column__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t MODIFY COLUMN c Int32",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableModifyColumnClause
    (Whitespace " ")
    (KeywordModify "MODIFY")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "c")
      (DataType
        (Whitespace " ")
        (KeywordInt32 "Int32")))))"#
  );
}

/// INSERT INTO t SELECT * FROM s: insert from select
#[test]
fn clickhouse__insert_into_select__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "INSERT INTO t SELECT * FROM s",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t"))
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (StarExpression
          (Whitespace " ")
          (Star "*"))))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "s")))))"#
  );
}

/// CREATE DICTIONARY d (id UInt64, name String) PRIMARY KEY id
#[test]
fn clickhouse__create_dictionary__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "CREATE DICTIONARY d (id UInt64, name String) PRIMARY KEY id",
    r#"(CreateDictionaryStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDictionary "DICTIONARY")
  (Whitespace " ")
  (Identifier "d")
  (Whitespace " ")
  (LParen "(")
  (Identifier "id")
  (Whitespace " ")
  (KeywordUint64 "UInt64")
  (Comma ",")
  (Whitespace " ")
  (Identifier "name")
  (Whitespace " ")
  (KeywordString "String")
  (RParen ")")
  (Whitespace " ")
  (KeywordPrimaryKey "PRIMARY KEY")
  (Whitespace " ")
  (Identifier "id"))"#
  );
}

/// SELECT * FROM t FINAL - FINAL modifier for ReplacingMergeTree deduplication
#[test]
fn clickhouse__select_from_final__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT * FROM t FINAL",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableAliasExpression
        (Whitespace " ")
        (Identifier "t")
        (Whitespace " ")
        (KeywordFinal "FINAL")))))"#
  );
}

/// ClickHouse `USE mydb`: switch active database
#[test]
fn clickhouse__commands__use__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "USE mydb",
    r#"(UseStatement
  (KeywordUse "USE")
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}
