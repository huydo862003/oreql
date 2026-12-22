use super::*;

/// SERIAL is a MySQL data type alias for BIGINT UNSIGNED NOT NULL AUTO_INCREMENT UNIQUE KEY
#[test]
fn mysql__tokenizer__serial__should_tokenize_as_keyword() {
  assert_token_stream!(
    MysqlDialect,
    "SERIAL",
    r#"(KeywordSerial "SERIAL")
(Eof "")"#
  );
}
