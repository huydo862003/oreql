use super::*;

/// TBLPROPERTIES is a Hive/Spark-specific keyword - MySQL tokenizes it as an identifier
#[test]
fn mysql__tokenizer__unsupported_keywords__tblproperties__should_tokenize_as_identifier() {
  assert_token_stream!(
    MysqlDialect,
    "TBLPROPERTIES",
    r#"(Identifier "TBLPROPERTIES")
(Eof "")"#
  );
}
