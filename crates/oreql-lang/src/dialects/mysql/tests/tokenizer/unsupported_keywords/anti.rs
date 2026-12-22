use super::*;

/// ANTI is a ClickHouse-specific join kind keyword - MySQL does not support ANTI joins
/// In MySQL, ANTI tokenizes as Identifier
#[test]
fn mysql__tokenizer__unsupported_keywords__anti__should_tokenize_as_identifier() {
  assert_token_stream!(
    MysqlDialect,
    "ANTI",
    r#"(Identifier "ANTI")
(Eof "")"#
  );
}
