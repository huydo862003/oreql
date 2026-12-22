use super::*;

#[test]
fn duckdb__tokenizer__keywords__create_drop_alter__should_tokenize() {
  assert_token_stream!(
    DuckdbDialect,
    "CREATE DROP ALTER TABLE VIEW INDEX SEQUENCE",
    r#"(KeywordCreate "CREATE")
(Whitespace " ")
(KeywordDrop "DROP")
(Whitespace " ")
(KeywordAlter "ALTER")
(Whitespace " ")
(KeywordTable "TABLE")
(Whitespace " ")
(KeywordView "VIEW")
(Whitespace " ")
(KeywordIndex "INDEX")
(Whitespace " ")
(KeywordSequence "SEQUENCE")
(Eof "")"#
  );
}

#[test]
fn duckdb__tokenizer__keywords__attach_detach__should_tokenize() {
  assert_token_stream!(
    DuckdbDialect,
    "ATTACH DETACH",
    r#"(KeywordAttach "ATTACH")
(Whitespace " ")
(KeywordDetach "DETACH")
(Eof "")"#
  );
}

#[test]
fn duckdb__tokenizer__keywords__macro__should_tokenize() {
  assert_token_stream!(
    DuckdbDialect,
    "MACRO",
    r#"(KeywordMacro "MACRO")
(Eof "")"#
  );
}
