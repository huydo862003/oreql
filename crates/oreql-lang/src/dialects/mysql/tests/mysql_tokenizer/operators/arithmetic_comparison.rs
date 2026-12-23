use super::*;

/// Tests that arithmetic operators are tokenized correctly
#[test]
fn mysql__arithmetic_operators__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "+",
    r#"(Plus "+")
(Eof "")"#
  );
  assert_token_stream!(
    MysqlDialect,
    "-",
    r#"(Minus "-")
(Eof "")"#
  );
  assert_token_stream!(
    MysqlDialect,
    "*",
    r#"(Star "*")
(Eof "")"#
  );
  assert_token_stream!(
    MysqlDialect,
    "/",
    r#"(Slash "/")
(Eof "")"#
  );
  assert_token_stream!(
    MysqlDialect,
    "%",
    r#"(Percent "%")
(Eof "")"#
  );
}

/* comparison */

/// Tests that comparison operators are tokenized correctly
#[test]
fn mysql__comparison_operators__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "=",
    r#"(Eq "=")
(Eof "")"#
  );
  assert_token_stream!(
    MysqlDialect,
    "!=",
    r#"(Neq "!=")
(Eof "")"#
  );
  assert_token_stream!(
    MysqlDialect,
    "<>",
    r#"(Neq "<>")
(Eof "")"#
  );
  assert_token_stream!(
    MysqlDialect,
    "<",
    r#"(Lt "<")
(Eof "")"#
  );
  assert_token_stream!(
    MysqlDialect,
    ">",
    r#"(Gt ">")
(Eof "")"#
  );
  assert_token_stream!(
    MysqlDialect,
    "<=",
    r#"(Lte "<=")
(Eof "")"#
  );
  assert_token_stream!(
    MysqlDialect,
    ">=",
    r#"(Gte ">=")
(Eof "")"#
  );
}

/* null-safe equality */

/// Tests that the null-safe equality operator is tokenized as NullSafeEq
#[test]
fn mysql__null_safe_eq__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "<=>",
    r#"(NullSafeEq "<=>")
(Eof "")"#
  );
}

/* logical */
