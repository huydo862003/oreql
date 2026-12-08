use super::*;

/* integer literals */

/// Integer number literal
#[test]
fn integer_literal() {
  assert_expression!(
    SqliteDialect,
    "42",
    r#"(NumberLiteral
  (Number "42"))"#
  );
}

/* decimal literals */

/// Decimal number literal
#[test]
fn decimal_literal() {
  assert_expression!(
    SqliteDialect,
    "3.14",
    r#"(NumberLiteral
  (Number "3.14"))"#
  );
}

/* string literals */

/// Single quoted string literal
#[test]
fn string_literal() {
  assert_expression!(
    SqliteDialect,
    "'hello'",
    r#"(StringLiteral
  (String "'hello'"))"#
  );
}

/* boolean literals */

/// Boolean TRUE literal
#[test]
fn boolean_true_literal() {
  assert_expression!(
    SqliteDialect,
    "TRUE",
    r#"(BooleanLiteral
  (KeywordTrue "TRUE"))"#
  );
}

/// Boolean FALSE literal
#[test]
fn boolean_false_literal() {
  assert_expression!(
    SqliteDialect,
    "FALSE",
    r#"(BooleanLiteral
  (KeywordFalse "FALSE"))"#
  );
}

/* null literals */

/// NULL literal
#[test]
fn null_literal() {
  assert_expression!(
    SqliteDialect,
    "NULL",
    r#"(NullLiteral
  (KeywordNull "NULL"))"#
  );
}

/* temporal literals */

/// CURRENT_TIME keyword parsed as function call
#[test]
fn current_time_literal() {
  assert_expression!(
    SqliteDialect,
    "CURRENT_TIME",
    r#"(FunctionCall
  (ColumnReference
    (KeywordCurrentTime "CURRENT_TIME")))"#
  );
}

/// CURRENT_DATE keyword parsed as function call
#[test]
fn current_date_literal() {
  assert_expression!(
    SqliteDialect,
    "CURRENT_DATE",
    r#"(FunctionCall
  (ColumnReference
    (KeywordCurrentDate "CURRENT_DATE")))"#
  );
}

/// CURRENT_TIMESTAMP keyword parsed as function call
#[test]
fn current_timestamp_literal() {
  assert_expression!(
    SqliteDialect,
    "CURRENT_TIMESTAMP",
    r#"(FunctionCall
  (ColumnReference
    (KeywordCurrentTimestamp "CURRENT_TIMESTAMP")))"#
  );
}

/* hex blob literal */

/// Hex blob literal x'FF' parsed as blob value
#[test]
#[ignore]
fn hex_blob_literal() {
  assert_expression!(
    SqliteDialect,
    "x'FF'",
    r#"(BlobLiteral
  (HexString "x'FF'"))"#
  );
}

/* hex integer literal */

/// Hex integer 0xFF parsed as numeric value
#[test]
#[ignore]
fn hex_integer_literal() {
  assert_expression!(
    SqliteDialect,
    "0xFF",
    r#"(NumberLiteral
  (HexString "0xFF"))"#
  );
}
