use super::*;

/// UNNEST has no parser support in Hive: it tokenizes as Identifier
#[test]
fn hive__tokenizer__unsupported_keywords__unnest__should_tokenize_as_identifier() {
  assert_token_stream!(
    HiveDialect,
    "UNNEST",
    r#"(Identifier "UNNEST")
(Eof "")"#
  );
}
