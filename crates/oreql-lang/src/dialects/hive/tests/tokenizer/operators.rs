use super::*;

#[test]
fn hive__tokenizer__colon__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    "city:STRING",
    r#"(Identifier "city")
(Colon ":")
(KeywordString "STRING")
(Eof "")"#
  );
}

/// Hive inherits the base dialect `::` (DColon) tokenizer behavior
#[test]
fn hive__tokenizer__operators__dcolon__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    "::",
    "(DColon \"::\")\n(Eof \"\")"
  );
}
