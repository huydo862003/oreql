use super::*;

/// CREATE TEMPORARY TABLE with ON COMMIT DELETE ROWS (ISO SQL)
#[test]
fn base__create_table__temp_on_commit_delete_rows__should_parse() {
  assert_tree!(
    "CREATE TEMPORARY TABLE t (id INT) ON COMMIT DELETE ROWS",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTemporary "TEMPORARY")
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
  (OnCommitProperty
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordCommit "COMMIT")
    (Whitespace " ")
    (KeywordDelete "DELETE")
    (Whitespace " ")
    (KeywordRows "ROWS")))"#
  );
}

/// CREATE TEMPORARY TABLE with ON COMMIT PRESERVE ROWS (ISO SQL)
#[test]
fn base__create_table__temp_on_commit_preserve_rows__should_parse() {
  assert_tree!(
    "CREATE TEMPORARY TABLE t (id INT) ON COMMIT PRESERVE ROWS",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTemporary "TEMPORARY")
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
  (OnCommitProperty
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordCommit "COMMIT")
    (Whitespace " ")
    (KeywordPreserve "PRESERVE")
    (Whitespace " ")
    (KeywordRows "ROWS")))"#
  );
}

/// CREATE TEMPORARY TABLE with ON COMMIT DROP (ISO SQL)
#[test]
fn base__create_table__temp_on_commit_drop__should_parse() {
  assert_tree!(
    "CREATE TEMPORARY TABLE t (id INT) ON COMMIT DROP",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTemporary "TEMPORARY")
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
  (OnCommitProperty
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordCommit "COMMIT")
    (Whitespace " ")
    (KeywordDrop "DROP")))"#
  );
}

/// CREATE TABLE with INHERITS clause (PostgreSQL-style table inheritance, ISO SQL OO extension)
#[test]
fn base__create_table__inherits__should_parse() {
  assert_tree!(
    "CREATE TABLE employee (salary NUMERIC) INHERITS (person)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "employee")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "salary")
    (DataType
      (Whitespace " ")
      (KeywordNumeric "NUMERIC")))
  (RParen ")")
  (InheritsProperty
    (Whitespace " ")
    (KeywordInherits "INHERITS")
    (Whitespace " ")
    (LParen "(")
    (Identifier "person")
    (RParen ")")))"#
  );
}
