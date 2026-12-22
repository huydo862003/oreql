use super::*;

/// SQLite FOREIGN KEY DEFERRABLE INITIALLY DEFERRED
#[test]
fn sqlite__create_table__fk_deferrable__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (col INT, FOREIGN KEY (col) REFERENCES t2(id) DEFERRABLE INITIALLY DEFERRED)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "col")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ForeignKeyConstraint
    (Whitespace " ")
    (KeywordForeignKey "FOREIGN KEY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (Identifier "col"))
    (RParen ")")
    (ReferencesConstraint
      (Whitespace " ")
      (KeywordReferences "REFERENCES")
      (Whitespace " ")
      (Identifier "t2")
      (LParen "(")
      (OrderedExpression
        (Identifier "id"))
      (RParen ")")
      (DeferrabilityClause
        (Whitespace " ")
        (KeywordDeferrable "DEFERRABLE"))
      (InitiallyClause
        (Whitespace " ")
        (KeywordInitially "INITIALLY")
        (Whitespace " ")
        (KeywordDeferred "DEFERRED"))))
  (RParen ")"))"#
  );
}

/// SQLite FOREIGN KEY MATCH clause
#[test]
fn sqlite__create_table__fk_match__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (col INT, FOREIGN KEY (col) REFERENCES t2(id) MATCH FULL)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "col")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ForeignKeyConstraint
    (Whitespace " ")
    (KeywordForeignKey "FOREIGN KEY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (Identifier "col"))
    (RParen ")")
    (ReferencesConstraint
      (Whitespace " ")
      (KeywordReferences "REFERENCES")
      (Whitespace " ")
      (Identifier "t2")
      (LParen "(")
      (OrderedExpression
        (Identifier "id"))
      (RParen ")")
      (FkMatchClause
        (Whitespace " ")
        (KeywordMatch "MATCH")
        (Whitespace " ")
        (KeywordFull "FULL"))))
  (RParen ")"))"#
  );
}

/// SQLite table-level FOREIGN KEY with ON DELETE/UPDATE
#[test]
fn sqlite__create_table__foreign_key__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (id INT, FOREIGN KEY (id) REFERENCES parent(id) ON DELETE CASCADE ON UPDATE SET NULL)",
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
  (Comma ",")
  (ForeignKeyConstraint
    (Whitespace " ")
    (KeywordForeignKey "FOREIGN KEY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (Identifier "id"))
    (RParen ")")
    (ReferencesConstraint
      (Whitespace " ")
      (KeywordReferences "REFERENCES")
      (Whitespace " ")
      (Identifier "parent")
      (LParen "(")
      (OrderedExpression
        (Identifier "id"))
      (RParen ")")
      (OnDeleteAction
        (Whitespace " ")
        (KeywordOn "ON")
        (Whitespace " ")
        (KeywordDelete "DELETE")
        (Whitespace " ")
        (KeywordCascade "CASCADE"))
      (OnUpdateAction
        (Whitespace " ")
        (KeywordOn "ON")
        (Whitespace " ")
        (KeywordUpdate "UPDATE")
        (Whitespace " ")
        (KeywordSet "SET")
        (Whitespace " ")
        (KeywordNull "NULL"))))
  (RParen ")"))"#
  );
}

/// SQLite column-level REFERENCES with ON DELETE CASCADE ON UPDATE SET NULL DEFERRABLE INITIALLY DEFERRED
#[test]
fn sqlite__create_table__col_fk_deferrable__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (id INT REFERENCES parent(id) ON DELETE CASCADE ON UPDATE SET NULL DEFERRABLE INITIALLY DEFERRED)",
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
    (ReferencesConstraint
      (Whitespace " ")
      (KeywordReferences "REFERENCES")
      (Whitespace " ")
      (Identifier "parent")
      (LParen "(")
      (OrderedExpression
        (Identifier "id"))
      (RParen ")")
      (OnDeleteAction
        (Whitespace " ")
        (KeywordOn "ON")
        (Whitespace " ")
        (KeywordDelete "DELETE")
        (Whitespace " ")
        (KeywordCascade "CASCADE"))
      (OnUpdateAction
        (Whitespace " ")
        (KeywordOn "ON")
        (Whitespace " ")
        (KeywordUpdate "UPDATE")
        (Whitespace " ")
        (KeywordSet "SET")
        (Whitespace " ")
        (KeywordNull "NULL"))
      (DeferrabilityClause
        (Whitespace " ")
        (KeywordDeferrable "DEFERRABLE"))
      (InitiallyClause
        (Whitespace " ")
        (KeywordInitially "INITIALLY")
        (Whitespace " ")
        (KeywordDeferred "DEFERRED"))))
  (RParen ")"))"#
  );
}
