use super::*;

/// BEFORE is a trigger keyword - Redshift does not support DDL triggers, so it tokenizes as Identifier
#[test]
fn redshift__tokenizer__unsupported_keywords__before__should_tokenize_as_identifier() {
  assert_token_stream!(
    RedshiftDialect,
    "BEFORE",
    r#"(Identifier "BEFORE")
(Eof "")"#
  );
}
