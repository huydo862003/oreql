use super::*;

/// FOREIGN KEY with ON DELETE NO ACTION and ON UPDATE NO ACTION
#[test]
fn sqlite__create_table_statement__with_fk_no_action__should_parse() {
  assert_tree!(
    SqliteDialect,
    r#"CREATE TABLE "Track" (FOREIGN KEY ("AlbumId") REFERENCES "Album" ("AlbumId") ON DELETE NO ACTION ON UPDATE NO ACTION)"#,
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
    (KeywordForeignKey "FOREIGN KEY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (ColumnReference
        (Identifier "\"AlbumId\"")))
    (RParen ")")
    (ReferencesConstraint
      (Whitespace " ")
      (KeywordReferences "REFERENCES")
      (TableReference
        (Whitespace " ")
        (Identifier "\"Album\""))
      (Whitespace " ")
      (LParen "(")
      (OrderedExpression
        (ColumnReference
          (Identifier "\"AlbumId\"")))
      (RParen ")")
      (OnDeleteAction
        (Whitespace " ")
        (KeywordOn "ON")
        (Whitespace " ")
        (KeywordDelete "DELETE")
        (Whitespace " ")
        (KeywordNo "NO")
        (Whitespace " ")
        (Identifier "ACTION"))
      (OnUpdateAction
        (Whitespace " ")
        (KeywordOn "ON")
        (Whitespace " ")
        (KeywordUpdate "UPDATE")
        (Whitespace " ")
        (KeywordNo "NO")
        (Whitespace " ")
        (Identifier "ACTION"))))
  (RParen ")"))"#
  );
}

/// FOREIGN KEY with ON DELETE CASCADE and ON UPDATE RESTRICT
#[test]
fn sqlite__create_table_statement__with_fk_cascade_and_restrict_actions__should_parse() {
  assert_tree!(
    SqliteDialect,
    r#"CREATE TABLE "Track" (FOREIGN KEY ("AlbumId") ON DELETE CASCADE ON UPDATE RESTRICT)"#,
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
    (KeywordForeignKey "FOREIGN KEY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (ColumnReference
        (Identifier "\"AlbumId\"")))
    (RParen ")"))
  (ErrorNode
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordDelete "DELETE")
    (Whitespace " ")
    (KeywordCascade "CASCADE")
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordUpdate "UPDATE")
    (Whitespace " ")
    (KeywordRestrict "RESTRICT"))
  (RParen ")"))"#
  );
}

/// FOREIGN KEY with ON DELETE SET NULL and ON UPDATE SET DEFAULT
#[test]
fn sqlite__create_table_statement__with_fk_set_null_and_set_default_actions__should_parse() {
  assert_tree!(
    SqliteDialect,
    r#"CREATE TABLE "Track" (FOREIGN KEY ("AlbumId") ON DELETE SET NULL ON UPDATE SET DEFAULT)"#,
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
    (KeywordForeignKey "FOREIGN KEY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (ColumnReference
        (Identifier "\"AlbumId\"")))
    (RParen ")"))
  (ErrorNode
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordDelete "DELETE")
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordNull "NULL")
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordUpdate "UPDATE")
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordDefault "DEFAULT"))
  (RParen ")"))"#
  );
}

/// Inline REFERENCES column constraint with ON DELETE CASCADE
#[test]
fn sqlite__create_table_statement__with_inline_reference_on_delete_cascade__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE store (mgr_id INTEGER NOT NULL UNIQUE REFERENCES staff ON UPDATE CASCADE)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "store"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "mgr_id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INTEGER"))
    (NotNullConstraint
      (Whitespace " ")
      (KeywordNot "NOT")
      (Whitespace " ")
      (KeywordNull "NULL"))
    (UniqueConstraint
      (Whitespace " ")
      (KeywordUnique "UNIQUE"))
    (ReferencesConstraint
      (Whitespace " ")
      (KeywordReferences "REFERENCES")
      (TableReference
        (Whitespace " ")
        (Identifier "staff"))
      (OnUpdateAction
        (Whitespace " ")
        (KeywordOn "ON")
        (Whitespace " ")
        (KeywordUpdate "UPDATE")
        (Whitespace " ")
        (KeywordCascade "CASCADE"))))
  (RParen ")"))"#
  );
}
