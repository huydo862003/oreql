use super::*;

/// Column-level CONSTRAINT with name before PRIMARY KEY
#[test]
fn sqlite__create_table_statement__with_named_primary_key_constraint__should_parse() {
  assert_tree!(
    SqliteDialect,
    r#"CREATE TABLE "foo t" ("foo t id" TEXT NOT NULL PRIMARY KEY)"#,
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "\"foo t\""))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "\"foo t id\"")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT"))
    (NotNullConstraint
      (Whitespace " ")
      (KeywordNot "NOT")
      (Whitespace " ")
      (KeywordNull "NULL"))
    (PrimaryKeyConstraint
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY")))
  (RParen ")"))"#
  );
}

/// Table-level CONSTRAINT with name before FOREIGN KEY
#[test]
fn sqlite__create_table_statement__with_named_foreign_key_table_constraint__should_parse() {
  assert_tree!(
    SqliteDialect,
    r#"CREATE TABLE "Track" (CONSTRAINT "PK_Track" FOREIGN KEY ("TrackId"))"#,
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "\"Track\""))
  (Whitespace " ")
  (LParen "(")
  (ForeignKeyConstraint
    (ConstraintName
      (KeywordConstraint "CONSTRAINT")
      (Whitespace " ")
      (Identifier "\"PK_Track\""))
    (Whitespace " ")
    (KeywordForeignKey "FOREIGN KEY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (ColumnReference
        (Identifier "\"TrackId\"")))
    (RParen ")"))
  (RParen ")"))"#
  );
}
