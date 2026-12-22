use super::*;

/// ASOF is a ClickHouse-specific join method keyword - MySQL does not support ASOF joins
/// In MySQL, ASOF tokenizes as Identifier
#[test]
fn mysql__tokenizer__unsupported_keywords__asof__should_tokenize_as_identifier() {
  assert_token_stream!(
    MysqlDialect,
    "ASOF",
    r#"(Identifier "ASOF")
(Eof "")"#
  );
}
