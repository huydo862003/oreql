use super::*;

/// GENERATE_SERIES function call with two arguments
#[test]
fn sqlite__function_calls__with_generate_series__should_parse() {
  assert_expression!(
    SqliteDialect,
    "GENERATE_SERIES(1, 5)",
    r#"(CallExpression
  (Identifier "GENERATE_SERIES")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "5"))
  (RParen ")"))"#
  );
}

/* INSTR */

/// SQLITE_VERSION function call with no arguments
#[test]
fn sqlite__function_calls__with_sqlite_version__should_parse() {
  assert_expression!(
    SqliteDialect,
    "SQLITE_VERSION()",
    r#"(CallExpression
  (Identifier "SQLITE_VERSION")
  (LParen "(")
  (RParen ")"))"#
  );
}

/* UNHEX */

/// TYPEOF function call with one argument
#[test]
fn sqlite__function_calls__with_typeof__should_parse() {
  assert_expression!(
    SqliteDialect,
    "typeof(x)",
    r#"(CallExpression
  (Identifier "typeof")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

/* LAST_INSERT_ROWID */

/// LAST_INSERT_ROWID function call with no arguments
#[test]
fn sqlite__function_calls__with_last_insert_rowid__should_parse() {
  assert_expression!(
    SqliteDialect,
    "last_insert_rowid()",
    r#"(CallExpression
  (Identifier "last_insert_rowid")
  (LParen "(")
  (RParen ")"))"#
  );
}

/* CHANGES */

/// CHANGES function call with no arguments
#[test]
fn sqlite__function_calls__with_changes__should_parse() {
  assert_expression!(
    SqliteDialect,
    "changes()",
    r#"(CallExpression
  (Identifier "changes")
  (LParen "(")
  (RParen ")"))"#
  );
}

/* DATETIME */
