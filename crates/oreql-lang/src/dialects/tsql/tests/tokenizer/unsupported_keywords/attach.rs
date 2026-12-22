use super::*;

/// ATTACH is a SQLite-specific keyword not in TSQL, tokenizes as Identifier
#[test]
fn tsql__tokenizer__unsupported_keywords__attach__should_tokenize_as_identifier() {
  assert_token_stream!(
    TsqlDialect,
    "ATTACH",
    r#"(Identifier "ATTACH")
(Eof "")"#
  );
}
