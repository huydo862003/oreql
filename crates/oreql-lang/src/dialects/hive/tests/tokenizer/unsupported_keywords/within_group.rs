use super::*;

/// WITHIN GROUP is a PostgreSQL ordered-set aggregate keyword: in Hive it tokenizes as Identifier
#[test]
fn hive__tokenizer__unsupported_keywords__within_group__should_tokenize_as_identifier() {
  assert_token_stream!(
    HiveDialect,
    "WITHIN",
    r#"(Identifier "WITHIN")
(Eof "")"#
  );
}
