use super::*;

/// PRAGMA is a SQLite-specific directive - T-SQL tokenizes it as Identifier
#[test]
fn tsql__tokenizer__unsupported_keywords__pragma__should_tokenize_as_identifier() {
  assert_token_stream!(
    TsqlDialect,
    "PRAGMA",
    r#"(Identifier "PRAGMA")
(Eof "")"#
  );
}
