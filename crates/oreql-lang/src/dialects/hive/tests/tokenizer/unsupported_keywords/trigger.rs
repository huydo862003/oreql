use super::*;

/// TRIGGER has no parser support in Hive: it tokenizes as Identifier
#[test]
fn hive__tokenizer__unsupported_keywords__trigger__should_tokenize_as_identifier() {
  assert_token_stream!(
    HiveDialect,
    "TRIGGER",
    r#"(Identifier "TRIGGER")
(Eof "")"#
  );
}
