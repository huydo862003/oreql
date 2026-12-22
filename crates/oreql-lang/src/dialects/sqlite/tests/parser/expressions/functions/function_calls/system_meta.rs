use super::*;

/// GENERATE_SERIES function call with two arguments
#[test]
fn sqlite__with_generate_series__basic__should_parse() {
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
fn sqlite__with_sqlite_version__basic__should_parse() {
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
fn sqlite__with_typeof__basic__should_parse() {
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

/* CHANGES */

/// CHANGES function call with no arguments
#[test]
fn sqlite__with_changes__basic__should_parse() {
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
