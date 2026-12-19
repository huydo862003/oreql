use super::*;

/// LISTEN keyword
#[test]
fn postgres__tokenizer__keyword_listen__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "LISTEN",
    r#"(KeywordListen "LISTEN")
(Eof "")"#
  );
}

/// NOTIFY keyword
#[test]
fn postgres__tokenizer__keyword_notify__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "NOTIFY",
    r#"(KeywordNotify "NOTIFY")
(Eof "")"#
  );
}

/// CONCURRENTLY keyword
#[test]
fn postgres__tokenizer__keyword_concurrently__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "CONCURRENTLY",
    r#"(KeywordConcurrently "CONCURRENTLY")
(Eof "")"#
  );
}
