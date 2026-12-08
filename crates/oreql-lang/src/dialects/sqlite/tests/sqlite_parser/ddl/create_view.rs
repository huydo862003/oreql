use super::*;

/// CREATE VIEW with a simple SELECT query
#[test]
fn create_view() {
  assert_tree!(
    SqliteDialect,
    "CREATE VIEW v AS SELECT 1",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (TableReference
    (Whitespace " ")
    (Identifier "v"))
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

/* if not exists */

/// CREATE VIEW with IF NOT EXISTS
#[test]
fn if_not_exists() {
  assert_tree!(
    SqliteDialect,
    "CREATE VIEW IF NOT EXISTS v AS SELECT 1",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (KeywordIf "IF")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordExists "EXISTS")
  (TableReference
    (Whitespace " ")
    (Identifier "v"))
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

/* temporary view */

/* column list */

/// CREATE VIEW with explicit column names
#[test]
fn column_list() {
  assert_tree!(
    SqliteDialect,
    "CREATE VIEW v (a, b) AS SELECT 1, 2",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (TableReference
    (Whitespace " ")
    (Identifier "v"))
  (Whitespace " ")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))
      (Comma ",")
      (NumberLiteral
        (Whitespace " ")
        (Number "2")))))"#
  );
}

/// CREATE TEMP VIEW
#[test]
fn temp_view() {
  assert_tree!(
    SqliteDialect,
    "CREATE TEMP VIEW v AS SELECT 1",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTemporary "TEMP")
  (Whitespace " ")
  (KeywordView "VIEW")
  (TableReference
    (Whitespace " ")
    (Identifier "v"))
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}
