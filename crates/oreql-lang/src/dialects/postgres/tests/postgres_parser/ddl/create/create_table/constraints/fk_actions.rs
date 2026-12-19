use super::*;

/// FOREIGN KEY with ON DELETE NO ACTION and ON UPDATE NO ACTION
#[test]
fn postgres__create_table__fk_no_action__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (FOREIGN KEY (album_id) REFERENCES album (album_id) ON DELETE NO ACTION ON UPDATE NO ACTION)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ForeignKeyConstraint
    (KeywordForeignKey "FOREIGN KEY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (Identifier "album_id"))
    (RParen ")")
    (ReferencesConstraint
      (Whitespace " ")
      (KeywordReferences "REFERENCES")
      (TableReference
        (Whitespace " ")
        (Identifier "album"))
      (Whitespace " ")
      (LParen "(")
      (OrderedExpression
        (Identifier "album_id"))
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

/// FOREIGN KEY with ON DELETE CASCADE
#[test]
fn postgres__create_table__fk_on_delete_cascade__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (FOREIGN KEY (album_id) REFERENCES album (album_id) ON DELETE CASCADE)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ForeignKeyConstraint
    (KeywordForeignKey "FOREIGN KEY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (Identifier "album_id"))
    (RParen ")")
    (ReferencesConstraint
      (Whitespace " ")
      (KeywordReferences "REFERENCES")
      (TableReference
        (Whitespace " ")
        (Identifier "album"))
      (Whitespace " ")
      (LParen "(")
      (OrderedExpression
        (Identifier "album_id"))
      (RParen ")")
      (OnDeleteAction
        (Whitespace " ")
        (KeywordOn "ON")
        (Whitespace " ")
        (KeywordDelete "DELETE")
        (Whitespace " ")
        (KeywordCascade "CASCADE"))))
  (RParen ")"))"#
  );
}

/// FOREIGN KEY with ON DELETE SET NULL and ON UPDATE SET DEFAULT
#[test]
fn postgres__create_table__fk_set_null_set_default__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (FOREIGN KEY (album_id) REFERENCES album (album_id) ON DELETE SET NULL ON UPDATE SET DEFAULT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ForeignKeyConstraint
    (KeywordForeignKey "FOREIGN KEY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (Identifier "album_id"))
    (RParen ")")
    (ReferencesConstraint
      (Whitespace " ")
      (KeywordReferences "REFERENCES")
      (TableReference
        (Whitespace " ")
        (Identifier "album"))
      (Whitespace " ")
      (LParen "(")
      (OrderedExpression
        (Identifier "album_id"))
      (RParen ")")
      (OnDeleteAction
        (Whitespace " ")
        (KeywordOn "ON")
        (Whitespace " ")
        (KeywordDelete "DELETE")
        (Whitespace " ")
        (KeywordSet "SET")
        (Whitespace " ")
        (KeywordNull "NULL"))
      (OnUpdateAction
        (Whitespace " ")
        (KeywordOn "ON")
        (Whitespace " ")
        (KeywordUpdate "UPDATE")
        (Whitespace " ")
        (KeywordSet "SET")
        (Whitespace " ")
        (KeywordDefault "DEFAULT"))))
  (RParen ")"))"#
  );
}

/// Inline REFERENCES column constraint with ON UPDATE CASCADE
#[test]
fn postgres__create_table__inline_references_on_update_cascade__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (mgr_id INTEGER NOT NULL REFERENCES staff ON UPDATE CASCADE)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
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
