use super::*;

/// AUTO_INCREMENT is a MySQL-specific column option: in PostgreSQL it tokenizes as Identifier
#[test]
fn postgres__tokenizer__unsupported_keywords__auto_increment__should_tokenize_as_identifier() {
  assert_token_stream!(
    PostgresDialect,
    "AUTO_INCREMENT",
    r#"(Identifier "AUTO_INCREMENT")
(Eof "")"#
  );
}
