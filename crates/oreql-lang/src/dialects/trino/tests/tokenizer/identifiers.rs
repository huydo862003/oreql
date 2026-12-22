use super::*;

/// Trino supports double-quoted identifiers
#[test]
fn trino__tokenizer__identifiers__double_quoted__should_tokenize() {
  assert_token_stream!(
    TrinoDialect,
    r#""my_table""#,
    r#"(Identifier "\"my_table\"")
(Eof "")"#
  );
}
