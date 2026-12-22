use super::*;

/// TBLPROPERTIES is a Hive/Spark-specific keyword - PostgreSQL tokenizes it as Identifier
#[test]
fn postgres__tokenizer__unsupported_keywords__tblproperties__should_tokenize_as_identifier() {
  assert_token_stream!(
    PostgresDialect,
    "TBLPROPERTIES",
    r#"(Identifier "TBLPROPERTIES")
(Eof "")"#
  );
}
