use super::*;

/// EACH is a trigger keyword (FOR EACH ROW) - Trino does not support triggers, so it tokenizes as Identifier
#[test]
fn trino__tokenizer__unsupported_keywords__each__should_tokenize_as_identifier() {
  assert_token_stream!(
    TrinoDialect,
    "EACH",
    r#"(Identifier "EACH")
(Eof "")"#
  );
}
