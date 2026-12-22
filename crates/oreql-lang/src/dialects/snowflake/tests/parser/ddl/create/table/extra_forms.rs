use super::*;

/// Snowflake CREATE OR ALTER TABLE t (col_def...)
#[test]
fn snowflake__create_or_alter_table__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE OR ALTER TABLE t (id INT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")"))"#
  );
}

/// Snowflake CREATE TABLE t USING TEMPLATE (SELECT ARRAY_AGG(...) FROM TABLE(...))
#[test]
fn snowflake__create_table__using_template__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t USING TEMPLATE (SELECT ARRAY_AGG(OBJECT_CONSTRUCT(*)) FROM TABLE(INFER_SCHEMA(LOCATION=>'@stage', FILE_FORMAT=>'fmt')))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (UsingProperty
    (Whitespace " ")
    (KeywordUsing "USING")
    (Whitespace " ")
    (Identifier "TEMPLATE"))
  (ErrorNode
    (Whitespace " ")
    (LParen "(")
    (KeywordSelect "SELECT")
    (Whitespace " ")
    (Identifier "ARRAY_AGG")
    (LParen "(")
    (Identifier "OBJECT_CONSTRUCT")
    (LParen "(")
    (Star "*")
    (RParen ")")
    (RParen ")")
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (KeywordTable "TABLE")
    (LParen "(")
    (Identifier "INFER_SCHEMA")
    (LParen "(")
    (Identifier "LOCATION")
    (FatArrow "=>")
    (String "'@stage'")
    (Comma ",")
    (Whitespace " ")
    (Identifier "FILE_FORMAT")
    (FatArrow "=>")
    (String "'fmt'")
    (RParen ")")
    (RParen ")")
    (RParen ")")))"#
  );
}

/// Snowflake CREATE TABLE t FROM ARCHIVE OF src
#[test]
fn snowflake__create_table__from_archive_of__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t FROM ARCHIVE OF src",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (TableCopyClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "ARCHIVE")
    (Whitespace " ")
    (Identifier "OF")
    (Whitespace " ")
    (Identifier "src")))"#
  );
}

/// Snowflake CREATE LOCAL TEMP TABLE
#[test]
fn snowflake__create_table__local_temp__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE LOCAL TEMP TABLE t (id INT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordLocal "LOCAL")
  (Whitespace " ")
  (KeywordTemp "TEMP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")"))"#
  );
}

/// Snowflake CREATE GLOBAL TEMP TABLE
#[test]
fn snowflake__create_table__global_temp__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE GLOBAL TEMP TABLE t (id INT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordGlobal "GLOBAL")
  (Whitespace " ")
  (KeywordTemp "TEMP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")"))"#
  );
}

/// Snowflake CREATE TABLE t CLONE src READ ONLY
#[test]
fn snowflake__create_table__clone_read_only__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t CLONE src READ ONLY",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (TableCopyClause
    (Whitespace " ")
    (KeywordClone "CLONE")
    (Whitespace " ")
    (Identifier "src"))
  (TableKeyValueProperty
    (Whitespace " ")
    (Identifier "READ")
    (Whitespace " ")
    (Identifier "ONLY")))"#
  );
}

/// Snowflake CREATE TABLE t ... COPY = (COMMENTS, TAGS, GRANTS)
#[test]
fn snowflake__create_table__copy_metadata__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t (id INT) COPY = (COMMENTS, TAGS, GRANTS)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (CopyMetadataProperty
    (Whitespace " ")
    (KeywordCopy "COPY")
    (Whitespace " ")
    (Eq "=")
    (Whitespace " ")
    (LParen "(")
    (Identifier "COMMENTS")
    (Comma ",")
    (Whitespace " ")
    (Identifier "TAGS")
    (Comma ",")
    (Whitespace " ")
    (KeywordGrants "GRANTS")
    (RParen ")")))"#
  );
}

/// Snowflake CREATE TABLE t FROM BACKUP SET backup_set IDENTIFIER 'backup_id'
#[test]
fn snowflake__create_table__from_backup_set__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t FROM BACKUP SET bk IDENTIFIER 'bk_001'",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (TableCopyClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "BACKUP")
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (Identifier "bk"))
  (TableKeyValueProperty
    (Whitespace " ")
    (Identifier "IDENTIFIER")
    (StringLiteral
      (Whitespace " ")
      (String "'bk_001'"))))"#
  );
}

/// Snowflake column IDENTITY (start, step) extended form
#[test]
fn snowflake__create_table__column_identity_start_step__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t (id INT IDENTITY(1, 1))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (GeneratedIdentityConstraint
      (Whitespace " ")
      (KeywordIdentity "IDENTITY")
      (TupleExpression
        (LParen "(")
        (NumberLiteral
          (Number "1"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

/// Snowflake column IDENTITY START n INCREMENT n ORDER
#[test]
fn snowflake__create_table__column_identity_start_increment__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t (id INT IDENTITY START 1 INCREMENT 1 ORDER)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (GeneratedIdentityConstraint
      (Whitespace " ")
      (KeywordIdentity "IDENTITY")
      (Whitespace " ")
      (KeywordStart "START")
      (Whitespace " ")
      (Number "1")
      (Whitespace " ")
      (KeywordIncrement "INCREMENT")
      (Whitespace " ")
      (Number "1")
      (Whitespace " ")
      (Identifier "ORDER")))
  (RParen ")"))"#
  );
}

/// Snowflake CREATE LOCAL TEMP TABLE t (column_def...)
#[test]
fn snowflake__create_local_temp_table__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE LOCAL TEMP TABLE t (id INT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordLocal "LOCAL")
  (Whitespace " ")
  (KeywordTemp "TEMP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")"))"#
  );
}

/// Snowflake CREATE VOLATILE TABLE t (column_def...)
#[test]
fn snowflake__create_volatile_table__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE VOLATILE TABLE t (id INT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordVolatile "VOLATILE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")"))"#
  );
}

/// Snowflake CREATE TABLE t CLONE src READ ONLY
#[test]
fn snowflake__create_table_clone_read_only__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE TABLE t CLONE src READ ONLY",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (TableCopyClause
    (Whitespace " ")
    (KeywordClone "CLONE")
    (Whitespace " ")
    (Identifier "src"))
  (TableKeyValueProperty
    (Whitespace " ")
    (Identifier "READ")
    (Whitespace " ")
    (Identifier "ONLY")))"#
  );
}
