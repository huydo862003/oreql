use super::*;

/// CACHE TABLE is a Spark SQL-specific statement: in Hive it tokenizes as Identifier
#[test]
fn hive__tokenizer__unsupported_keywords__cache__should_tokenize_as_identifier() {
  assert_token_stream!(
    HiveDialect,
    "CACHE",
    r#"(Identifier "CACHE")
(Eof "")"#
  );
}
