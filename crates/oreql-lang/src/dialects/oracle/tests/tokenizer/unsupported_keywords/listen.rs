use super::*;

/// LISTEN is a PostgreSQL-specific keyword not in Oracle
/// Oracle extends base tokenizer but LISTEN is not in the base, tokenizes as Identifier
#[test]
fn oracle__tokenizer__unsupported_keywords__listen__should_tokenize_as_identifier() {
  assert_token_stream!(
    OracleDialect,
    "LISTEN",
    r#"(Identifier "LISTEN")
(Eof "")"#
  );
}
