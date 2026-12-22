use super::*;

/// TBLPROPERTIES is not supported in SQLite: it tokenizes as Identifier
#[test]
fn sqlite__tokenizer__unsupported_keywords__tblproperties__should_tokenize_as_identifier() {
  assert_token_stream!(
    SqliteDialect,
    "TBLPROPERTIES",
    r#"(Identifier "TBLPROPERTIES")
(Eof "")"#
  );
}
