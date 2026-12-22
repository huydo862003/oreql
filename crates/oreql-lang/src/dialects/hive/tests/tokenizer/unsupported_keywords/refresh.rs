use super::*;

/// REFRESH is not a supported standalone statement in Hive: it tokenizes as Identifier
#[test]
fn hive__tokenizer__unsupported_keywords__refresh__should_tokenize_as_identifier() {
  assert_token_stream!(
    HiveDialect,
    "REFRESH",
    r#"(Identifier "REFRESH")
(Eof "")"#
  );
}
