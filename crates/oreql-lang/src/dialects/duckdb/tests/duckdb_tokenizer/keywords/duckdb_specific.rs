use super::*;

#[test]
fn duckdb__tokenizer__keywords__install_load__should_tokenize() {
  assert_token_stream!(
    DuckdbDialect,
    "INSTALL LOAD",
    r#"(KeywordInstall "INSTALL")
(Whitespace " ")
(KeywordLoad "LOAD")
(Eof "")"#
  );
}

#[test]
fn duckdb__tokenizer__keywords__checkpoint__should_tokenize() {
  assert_token_stream!(
    DuckdbDialect,
    "CHECKPOINT",
    r#"(KeywordCheckpoint "CHECKPOINT")
(Eof "")"#
  );
}

#[test]
fn duckdb__tokenizer__keywords__returning__should_tokenize() {
  assert_token_stream!(
    DuckdbDialect,
    "RETURNING",
    r#"(KeywordReturning "RETURNING")
(Eof "")"#
  );
}
