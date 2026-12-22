use super::*;

/// QUALIFY is not supported in PostgreSQL: it tokenizes as Identifier
#[test]
fn postgres__tokenizer__unsupported_keywords__qualify__should_tokenize_as_identifier() {
  assert_token_stream!(
    PostgresDialect,
    "QUALIFY",
    r#"(Identifier "QUALIFY")
(Eof "")"#
  );
}
