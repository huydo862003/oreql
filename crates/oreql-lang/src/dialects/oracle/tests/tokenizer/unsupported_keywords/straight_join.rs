use super::*;

/// STRAIGHT_JOIN is a MySQL optimizer hint - Oracle tokenizes it as Identifier
#[test]
fn oracle__tokenizer__unsupported_keywords__straight_join__should_tokenize_as_identifier() {
  assert_token_stream!(
    OracleDialect,
    "STRAIGHT_JOIN",
    r#"(Identifier "STRAIGHT_JOIN")
(Eof "")"#
  );
}
