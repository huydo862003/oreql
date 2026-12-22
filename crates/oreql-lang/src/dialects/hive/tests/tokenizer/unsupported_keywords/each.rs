use super::*;

/// EACH has no parser support in Hive: it tokenizes as Identifier
#[test]
fn hive__tokenizer__unsupported_keywords__each__should_tokenize_as_identifier() {
  assert_token_stream!(
    HiveDialect,
    "EACH",
    r#"(Identifier "EACH")
(Eof "")"#
  );
}
