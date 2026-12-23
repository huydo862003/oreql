use super::*;

#[test]
fn hive__tokenizer__colon__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    "city:STRING",
    r#"(Identifier "city")
(Colon ":")
(KeywordString "STRING")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__arithmetic_operators__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    "+",
    r#"(Plus "+")
(Eof "")"#
  );
  assert_token_stream!(
    HiveDialect,
    "-",
    r#"(Minus "-")
(Eof "")"#
  );
  assert_token_stream!(
    HiveDialect,
    "*",
    r#"(Star "*")
(Eof "")"#
  );
  assert_token_stream!(
    HiveDialect,
    "/",
    r#"(Slash "/")
(Eof "")"#
  );
  assert_token_stream!(
    HiveDialect,
    "%",
    r#"(Percent "%")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__comparison_operators__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    "=",
    r#"(Eq "=")
(Eof "")"#
  );
  assert_token_stream!(
    HiveDialect,
    "!=",
    r#"(Neq "!=")
(Eof "")"#
  );
  assert_token_stream!(
    HiveDialect,
    "<>",
    r#"(Neq "<>")
(Eof "")"#
  );
  assert_token_stream!(
    HiveDialect,
    "<",
    r#"(Lt "<")
(Eof "")"#
  );
  assert_token_stream!(
    HiveDialect,
    ">",
    r#"(Gt ">")
(Eof "")"#
  );
  assert_token_stream!(
    HiveDialect,
    "<=",
    r#"(Lte "<=")
(Eof "")"#
  );
  assert_token_stream!(
    HiveDialect,
    ">=",
    r#"(Gte ">=")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__concatenation__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    "||",
    r#"(DPipe "||")
(Eof "")"#
  );
}
