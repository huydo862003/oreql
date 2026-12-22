use super::*;

/// APPLY is a T-SQL keyword for CROSS APPLY / OUTER APPLY - PostgreSQL does not support it
/// In PostgreSQL, APPLY tokenizes as Identifier
#[test]
fn postgres__tokenizer__unsupported_keywords__apply__should_tokenize_as_identifier() {
  assert_token_stream!(
    PostgresDialect,
    "APPLY",
    r#"(Identifier "APPLY")
(Eof "")"#
  );
}
