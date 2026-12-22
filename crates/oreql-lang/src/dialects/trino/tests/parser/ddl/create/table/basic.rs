use super::*;

/// Trino basic CREATE TABLE
#[test]
fn trino__ddl__create_table__basic__should_parse() {
  assert_tree!(
    TrinoDialect,
    "CREATE TABLE users (id INTEGER, name VARCHAR)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "users")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInteger "INTEGER")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "name")
    (DataType
      (Whitespace " ")
      (KeywordVarchar "VARCHAR")))
  (RParen ")"))"#
  );
}

/// Trino CREATE TABLE column COMMENT 'text'
#[test]
fn trino__ddl__create_table__column_comment__should_parse() {
  assert_tree!(
    TrinoDialect,
    "CREATE TABLE t (id INTEGER COMMENT 'the id')",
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
      (KeywordInteger "INTEGER"))
    (CommentConstraint
      (Whitespace " ")
      (KeywordComment "COMMENT")
      (StringLiteral
        (Whitespace " ")
        (String "'the id'"))))
  (RParen ")"))"#
  );
}

/// Trino CREATE TABLE column WITH (property = val)
#[test]
fn trino__ddl__create_table__column_with_properties__should_parse() {
  assert_tree!(
    TrinoDialect,
    "CREATE TABLE t (id INTEGER WITH (p = 1))",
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
      (KeywordInteger "INTEGER"))
    (ColumnWithPropertiesConstraint
      (Whitespace " ")
      (KeywordWith "WITH")
      (Whitespace " ")
      (LParen "(")
      (Identifier "p")
      (Whitespace " ")
      (Eq "=")
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))
      (RParen ")")))
  (RParen ")"))"#
  );
}

/// Trino CREATE TABLE ... COMMENT 'table comment'
#[test]
fn trino__ddl__create_table__table_comment__should_parse() {
  assert_tree!(
    TrinoDialect,
    "CREATE TABLE t (id INTEGER) COMMENT 'my table'",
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
      (KeywordInteger "INTEGER")))
  (RParen ")")
  (CommentProperty
    (Whitespace " ")
    (KeywordComment "COMMENT")
    (StringLiteral
      (Whitespace " ")
      (String "'my table'"))))"#
  );
}

/// Trino CREATE TABLE t (LIKE s INCLUDING PROPERTIES)
#[test]
fn trino__ddl__create_table__like_including_properties__should_parse() {
  assert_tree!(
    TrinoDialect,
    "CREATE TABLE t (LIKE s INCLUDING PROPERTIES)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (TableCopyClause
    (KeywordLike "LIKE")
    (Whitespace " ")
    (Identifier "s")
    (Whitespace " ")
    (KeywordIncluding "INCLUDING")
    (Whitespace " ")
    (KeywordProperties "PROPERTIES"))
  (RParen ")"))"#
  );
}

/// Trino CREATE TABLE IF NOT EXISTS
#[test]
fn trino__ddl__create_table__if_not_exists__should_parse() {
  assert_tree!(
    TrinoDialect,
    "CREATE TABLE IF NOT EXISTS t (id INTEGER)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInteger "INTEGER")))
  (RParen ")"))"#
  );
}

/// Trino CREATE TABLE with inline PRIMARY KEY constraint
#[test]
fn trino__ddl__create_table__primary_key_constraint__should_parse() {
  assert_tree!(
    TrinoDialect,
    "CREATE TABLE t (id INTEGER PRIMARY KEY)",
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
      (KeywordInteger "INTEGER"))
    (PrimaryKeyConstraint
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY")))
  (RParen ")"))"#
  );
}
