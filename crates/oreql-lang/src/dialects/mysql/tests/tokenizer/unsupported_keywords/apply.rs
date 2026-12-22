use super::*;

/// APPLY is a T-SQL keyword for CROSS APPLY / OUTER APPLY - MySQL does not support it
/// In MySQL, APPLY tokenizes as Identifier
#[test]
fn mysql__tokenizer__unsupported_keywords__apply__should_tokenize_as_identifier() {
  assert_token_stream!(
    MysqlDialect,
    "APPLY",
    r#"(Identifier "APPLY")
(Eof "")"#
  );
}
