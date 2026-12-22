use super::*;

/// GLOBAL (for GLOBAL TEMPORARY tables or GLOBAL variables) is not supported in SQLite
/// In SQLite, GLOBAL tokenizes as Identifier
#[test]
fn sqlite__tokenizer__unsupported_keywords__global__should_tokenize_as_identifier() {
  assert_token_stream!(
    SqliteDialect,
    "GLOBAL",
    r#"(Identifier "GLOBAL")
(Eof "")"#
  );
}
