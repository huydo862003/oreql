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

#[test]
fn sqlite__greatest__should_parse() {
  assert_expression!(
    SqliteDialect,
    "GREATEST(a, b, c)",
    r#"(CallExpression
  (Identifier "GREATEST")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (Comma ",")
  (Whitespace " ")
  (Identifier "c")
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__least__should_parse() {
  assert_expression!(
    SqliteDialect,
    "LEAST(a, b, c)",
    r#"(CallExpression
  (Identifier "LEAST")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (Comma ",")
  (Whitespace " ")
  (Identifier "c")
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__count_distinct__should_parse() {
  assert_expression!(
    SqliteDialect,
    "COUNT(DISTINCT col)",
    r#"(CallExpression
  (Identifier "COUNT")
  (LParen "(")
  (SetQuantifier
    (KeywordDistinct "DISTINCT"))
  (Whitespace " ")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__coalesce_null_first__should_parse() {
  assert_expression!(
    SqliteDialect,
    "COALESCE(NULL, a, b)",
    r#"(CallExpression
  (Identifier "COALESCE")
  (LParen "(")
  (NullLiteral
    (KeywordNull "NULL"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}
