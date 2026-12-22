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

/// Multirange data type keywords
#[test]
fn postgres__tokenizer__multirange_types__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "INT4MULTIRANGE INT8MULTIRANGE NUMMULTIRANGE TSMULTIRANGE TSTZMULTIRANGE DATEMULTIRANGE",
    r#"(KeywordInt4multirange "INT4MULTIRANGE")
(Whitespace " ")
(KeywordInt8multirange "INT8MULTIRANGE")
(Whitespace " ")
(KeywordNummultirange "NUMMULTIRANGE")
(Whitespace " ")
(KeywordTsmultirange "TSMULTIRANGE")
(Whitespace " ")
(KeywordTstzmultirange "TSTZMULTIRANGE")
(Whitespace " ")
(KeywordDatemultirange "DATEMULTIRANGE")
(Eof "")"#
  );
}
