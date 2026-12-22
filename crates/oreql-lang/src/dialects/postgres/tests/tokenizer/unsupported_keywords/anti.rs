use super::*;

/// ANTI is a ClickHouse-specific join kind keyword - PostgreSQL does not support ANTI joins
/// In PostgreSQL, ANTI tokenizes as Identifier
#[test]
fn postgres__tokenizer__unsupported_keywords__anti__should_tokenize_as_identifier() {
  assert_token_stream!(
    PostgresDialect,
    "ANTI",
    r#"(Identifier "ANTI")
(Eof "")"#
  );
}
