use super::*;

/// APPLY is a TSQL CROSS/OUTER APPLY keyword: in Hive it tokenizes as Identifier
#[test]
fn hive__tokenizer__unsupported_keywords__apply__should_tokenize_as_identifier() {
  assert_token_stream!(
    HiveDialect,
    "APPLY",
    r#"(Identifier "APPLY")
(Eof "")"#
  );
}
