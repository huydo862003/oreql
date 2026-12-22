use super::*;

#[test]
fn duckdb__tokenizer__identifiers__double_quoted__should_tokenize() {
  assert_token_stream!(
    DuckdbDialect,
    r#""my_table""#,
    r#"(Identifier "\"my_table\"")
(Eof "")"#
  );
}

#[test]
fn duckdb__tokenizer__identifiers__dollar_param__should_tokenize() {
  assert_token_stream!(
    DuckdbDialect,
    "$1 $2 $param",
    r#"(Variable "$1")
(Whitespace " ")
(Variable "$2")
(Whitespace " ")
(Variable "$param")
(Eof "")"#
  );
}
