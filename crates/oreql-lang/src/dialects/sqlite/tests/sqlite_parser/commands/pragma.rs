use super::*;

/// PRAGMA reads a configuration value
#[test]
fn read_value() {
  assert_tree!(
    SqliteDialect,
    "PRAGMA table_info",
    r#"(PragmaStatement
  (KeywordPragma "PRAGMA")
  (ColumnReference
    (Whitespace " ")
    (Identifier "table_info")))"#
  );
}

/// PRAGMA with function call syntax queries a table
#[test]
fn function_call() {
  assert_tree!(
    SqliteDialect,
    "PRAGMA table_info(users)",
    r#"(PragmaStatement
  (KeywordPragma "PRAGMA")
  (FunctionCall
    (ColumnReference
      (Whitespace " ")
      (Identifier "table_info"))
    (LParen "(")
    (ColumnReference
      (Identifier "users"))
    (RParen ")")))"#
  );
}

/* assignment form */

/// PRAGMA with assignment form sets a configuration value
#[test]
#[ignore]
fn assignment_form() {
  assert_tree!(
    SqliteDialect,
    "PRAGMA foreign_keys = ON",
    r#"(PragmaStatement
  (KeywordPragma "PRAGMA")
  (ColumnReference
    (Whitespace " ")
    (Identifier "foreign_keys"))
  (Whitespace " ")
  (Eq "=")
  (ColumnReference
    (Whitespace " ")
    (KeywordOn "ON")))"#
  );
}

/* schema-qualified */

/// PRAGMA with schema-qualified name uses DotExpression
#[test]
fn schema_qualified() {
  assert_tree!(
    SqliteDialect,
    "PRAGMA schema.table_info",
    r#"(PragmaStatement
  (KeywordPragma "PRAGMA")
  (DotExpression
    (ColumnReference
      (Whitespace " ")
      (KeywordSchema "schema"))
    (Dot ".")
    (Identifier "table_info")))"#
  );
}
