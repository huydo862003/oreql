use super::*;

/// ASOF is a ClickHouse-specific join method keyword - PostgreSQL does not support ASOF joins
/// In PostgreSQL, ASOF tokenizes as Identifier
#[test]
fn postgres__tokenizer__unsupported_keywords__asof__should_tokenize_as_identifier() {
  assert_token_stream!(
    PostgresDialect,
    "ASOF",
    r#"(Identifier "ASOF")
(Eof "")"#
  );
}
