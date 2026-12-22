use super::*;

#[test]
fn duckdb__tokenizer__comments__line_comment__should_tokenize() {
  assert_token_stream!(
    DuckdbDialect,
    "SELECT 1 -- comment",
    r#"(KeywordSelect "SELECT")
(Whitespace " ")
(Number "1")
(Whitespace " ")
(LineComment "-- comment")
(Eof "")"#
  );
}

#[test]
fn duckdb__tokenizer__comments__block_comment__should_tokenize() {
  assert_token_stream!(
    DuckdbDialect,
    "SELECT /* comment */ 1",
    r#"(KeywordSelect "SELECT")
(Whitespace " ")
(BlockComment "/* comment */")
(Whitespace " ")
(Number "1")
(Eof "")"#
  );
}

#[test]
fn duckdb__tokenizer__comments__nested_block_comment__should_tokenize() {
  assert_token_stream!(
    DuckdbDialect,
    "SELECT /* outer /* inner */ outer */ 1",
    r#"(KeywordSelect "SELECT")
(Whitespace " ")
(BlockComment "/* outer /* inner */ outer */")
(Whitespace " ")
(Number "1")
(Eof "")"#
  );
}
