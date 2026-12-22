use super::*;

/// UNCACHE is a Spark-specific keyword: in SQLite it tokenizes as Identifier
#[test]
fn sqlite__tokenizer__unsupported_keywords__uncache__should_tokenize_as_identifier() {
  assert_token_stream!(
    SqliteDialect,
    "UNCACHE",
    r#"(Identifier "UNCACHE")
(Eof "")"#
  );
}
