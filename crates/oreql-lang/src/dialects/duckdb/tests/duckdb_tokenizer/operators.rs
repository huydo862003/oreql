use super::*;

#[test]
fn duckdb__tokenizer__operators__arithmetic__should_tokenize() {
  assert_token_stream!(
    DuckdbDialect,
    "+ - * / % **",
    r#"(Plus "+")
(Whitespace " ")
(Minus "-")
(Whitespace " ")
(Star "*")
(Whitespace " ")
(Slash "/")
(Whitespace " ")
(Percent "%")
(Whitespace " ")
(DStar "**")
(Eof "")"#
  );
}

#[test]
fn duckdb__tokenizer__operators__comparison__should_tokenize() {
  assert_token_stream!(
    DuckdbDialect,
    "= <> != < > <= >= <=>",
    r#"(Eq "=")
(Whitespace " ")
(Neq "<>")
(Whitespace " ")
(Neq "!=")
(Whitespace " ")
(Lt "<")
(Whitespace " ")
(Gt ">")
(Whitespace " ")
(Lte "<=")
(Whitespace " ")
(Gte ">=")
(Whitespace " ")
(Lte "<=")
(Gt ">")
(Eof "")"#
  );
}

#[test]
fn duckdb__tokenizer__operators__double_colon_cast__should_tokenize() {
  assert_token_stream!(
    DuckdbDialect,
    "expr::INTEGER",
    r#"(Identifier "expr")
(DColon "::")
(KeywordInteger "INTEGER")
(Eof "")"#
  );
}

#[test]
fn duckdb__tokenizer__operators__arrow_struct__should_tokenize() {
  assert_token_stream!(
    DuckdbDialect,
    "-> ->>",
    r#"(Arrow "->")
(Whitespace " ")
(DArrow "->>")
(Eof "")"#
  );
}

#[test]
fn duckdb__tokenizer__operators__lambda__should_tokenize() {
  assert_token_stream!(
    DuckdbDialect,
    "x -> x + 1",
    r#"(Identifier "x")
(Whitespace " ")
(Arrow "->")
(Whitespace " ")
(Identifier "x")
(Whitespace " ")
(Plus "+")
(Whitespace " ")
(Number "1")
(Eof "")"#
  );
}

#[test]
fn duckdb__tokenizer__operators__bitwise__should_tokenize() {
  assert_token_stream!(
    DuckdbDialect,
    "& | ^ ~ << >>",
    r#"(Amp "&")
(Whitespace " ")
(Pipe "|")
(Whitespace " ")
(Caret "^")
(Whitespace " ")
(Tilde "~")
(Whitespace " ")
(DLt "<<")
(Whitespace " ")
(DGt ">>")
(Eof "")"#
  );
}

#[test]
fn duckdb__tokenizer__operators__concat__should_tokenize() {
  assert_token_stream!(
    DuckdbDialect,
    "|| &&",
    r#"(DPipe "||")
(Whitespace " ")
(DAmp "&&")
(Eof "")"#
  );
}
