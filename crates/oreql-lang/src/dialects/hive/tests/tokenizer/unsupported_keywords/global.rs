use super::*;

/// GLOBAL is not a Hive keyword: in Hive it tokenizes as Identifier
#[test]
fn hive__tokenizer__unsupported_keywords__global__should_tokenize_as_identifier() {
  assert_token_stream!(
    HiveDialect,
    "GLOBAL",
    r#"(Identifier "GLOBAL")
(Eof "")"#
  );
}
