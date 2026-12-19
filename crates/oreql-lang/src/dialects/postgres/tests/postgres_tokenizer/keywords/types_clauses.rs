use super::*;

/// LATERAL keyword
#[test]
fn postgres__tokenizer__keyword_lateral__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "LATERAL",
    r#"(KeywordLateral "LATERAL")
(Eof "")"#
  );
}

/// SERIAL keyword
#[test]
fn postgres__tokenizer__keyword_serial__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "SERIAL",
    r#"(KeywordSerial "SERIAL")
(Eof "")"#
  );
}

/// BIGSERIAL keyword
#[test]
fn postgres__tokenizer__keyword_bigserial__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "BIGSERIAL",
    r#"(KeywordBigserial "BIGSERIAL")
(Eof "")"#
  );
}

/// SMALLSERIAL keyword
#[test]
fn postgres__tokenizer__keyword_smallserial__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "SMALLSERIAL",
    r#"(KeywordSmallserial "SMALLSERIAL")
(Eof "")"#
  );
}

/// RETURNING keyword
#[test]
fn postgres__tokenizer__keyword_returning__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "RETURNING",
    r#"(KeywordReturning "RETURNING")
(Eof "")"#
  );
}
