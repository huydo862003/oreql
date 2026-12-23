use super::*;

#[test]
fn redshift__create_table__if_not_exists__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE IF NOT EXISTS t (id INT)",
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
      (KeywordInt "INT")))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__create_table__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (id INT)",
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
  (RParen ")"))"#
  );
}

#[test]
fn redshift__create_table__not_null__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (id INT NOT NULL, name VARCHAR(256))",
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
    (NotNullConstraint
      (Whitespace " ")
      (KeywordNot "NOT")
      (Whitespace " ")
      (KeywordNull "NULL")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "name")
    (DataType
      (Whitespace " ")
      (KeywordVarchar "VARCHAR")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "256"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__create_table__as__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t AS SELECT a FROM src",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "a")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "src")))))"#
  );
}

#[test]
fn redshift__create_table__default__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (id INT DEFAULT 0, active BOOLEAN DEFAULT TRUE)",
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
    (DefaultConstraint
      (Whitespace " ")
      (KeywordDefault "DEFAULT")
      (NumberLiteral
        (Whitespace " ")
        (Number "0"))))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "active")
    (DataType
      (Whitespace " ")
      (KeywordBoolean "BOOLEAN"))
    (DefaultConstraint
      (Whitespace " ")
      (KeywordDefault "DEFAULT")
      (BooleanLiteral
        (Whitespace " ")
        (KeywordTrue "TRUE"))))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__create_table__temp__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TEMP TABLE tmp (id INT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTemp "TEMP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "tmp")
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

#[test]
fn redshift__create_table__temporary__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TEMPORARY TABLE tmp (id INT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTemporary "TEMPORARY")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "tmp")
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

#[test]
fn redshift__create_table__schema_qualified__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE myschema.t (id INT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (Identifier "myschema")
    (Dot ".")
    (Identifier "t"))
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

#[test]
fn redshift__create_table__backup_no__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (id INT) BACKUP NO",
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
  (BackupProperty
    (Whitespace " ")
    (KeywordBackup "BACKUP")
    (Whitespace " ")
    (KeywordNo "NO")))"#
  );
}

#[test]
fn redshift__create_table__backup_yes__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (id INT) BACKUP YES",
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
  (BackupProperty
    (Whitespace " ")
    (KeywordBackup "BACKUP")
    (Whitespace " ")
    (Identifier "YES")))"#
  );
}

#[test]
fn redshift__create_table__default_expression__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (created_at TIMESTAMP DEFAULT GETDATE())",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "created_at")
    (DataType
      (Whitespace " ")
      (KeywordTimestamp "TIMESTAMP"))
    (DefaultConstraint
      (Whitespace " ")
      (KeywordDefault "DEFAULT")
      (CallExpression
        (Whitespace " ")
        (Identifier "GETDATE")
        (LParen "(")
        (RParen ")"))))
  (RParen ")"))"#
  );
}
