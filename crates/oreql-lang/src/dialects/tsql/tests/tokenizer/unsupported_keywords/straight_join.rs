use super::*;

/// STRAIGHT_JOIN is a MySQL optimizer hint - T-SQL tokenizes it as Identifier
#[test]
fn tsql__tokenizer__unsupported_keywords__straight_join__should_tokenize_as_identifier() {
  assert_token_stream!(
    TsqlDialect,
    "STRAIGHT_JOIN",
    r#"(Identifier "STRAIGHT_JOIN")
(Eof "")"#
  );
}
