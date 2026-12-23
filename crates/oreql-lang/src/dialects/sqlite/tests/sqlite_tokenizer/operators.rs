use super::*;

/* arithmetic */

/// Tests that arithmetic operators are tokenized correctly
#[test]
fn sqlite__arithmetic_operators__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "+",
    r#"(Plus "+")
(Eof "")"#
  );
  assert_token_stream!(
    SqliteDialect,
    "-",
    r#"(Minus "-")
(Eof "")"#
  );
  assert_token_stream!(
    SqliteDialect,
    "*",
    r#"(Star "*")
(Eof "")"#
  );
  assert_token_stream!(
    SqliteDialect,
    "/",
    r#"(Slash "/")
(Eof "")"#
  );
  assert_token_stream!(
    SqliteDialect,
    "%",
    r#"(Percent "%")
(Eof "")"#
  );
}

/* concatenation */

/// Tests that the string concatenation operator is tokenized as DPipe
#[test]
fn sqlite__concatenation__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "||",
    r#"(DPipe "||")
(Eof "")"#
  );
}

/* comparison */

/// Tests that comparison operators are tokenized correctly
#[test]
fn sqlite__comparison_operators__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "=",
    r#"(Eq "=")
(Eof "")"#
  );
  assert_token_stream!(
    SqliteDialect,
    "==",
    r#"(Eq "==")
(Eof "")"#
  );
  assert_token_stream!(
    SqliteDialect,
    "!=",
    r#"(Neq "!=")
(Eof "")"#
  );
  assert_token_stream!(
    SqliteDialect,
    "<>",
    r#"(Neq "<>")
(Eof "")"#
  );
  assert_token_stream!(
    SqliteDialect,
    "<",
    r#"(Lt "<")
(Eof "")"#
  );
  assert_token_stream!(
    SqliteDialect,
    ">",
    r#"(Gt ">")
(Eof "")"#
  );
  assert_token_stream!(
    SqliteDialect,
    "<=",
    r#"(Lte "<=")
(Eof "")"#
  );
  assert_token_stream!(
    SqliteDialect,
    ">=",
    r#"(Gte ">=")
(Eof "")"#
  );
}

/* bitwise */

/// Tests that bitwise shift operators produce two separate tokens
#[test]
fn sqlite__bitwise_shift__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "<<",
    r#"(Lt "<")
(Lt "<")
(Eof "")"#
  );
  assert_token_stream!(
    SqliteDialect,
    ">>",
    r#"(Gt ">")
(Gt ">")
(Eof "")"#
  );
}

/// Tests that bitwise operators are tokenized correctly
#[test]
fn sqlite__bitwise_operators__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "&",
    r#"(Amp "&")
(Eof "")"#
  );
  assert_token_stream!(
    SqliteDialect,
    "|",
    r#"(Pipe "|")
(Eof "")"#
  );
  assert_token_stream!(
    SqliteDialect,
    "~",
    r#"(Tilde "~")
(Eof "")"#
  );
}

/* json */

/// Tests that JSON operators are tokenized correctly
#[test]
fn sqlite__json_operators__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "->",
    r#"(Arrow "->")
(Eof "")"#
  );
  assert_token_stream!(
    SqliteDialect,
    "->>",
    r#"(DArrow "->>")
(Eof "")"#
  );
}
