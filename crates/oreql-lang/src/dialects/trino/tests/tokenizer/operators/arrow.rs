use super::*;

/// Trino -> lambda arrow operator tokenizes as Arrow
#[test]
fn trino__tokenizer__operators__arrow__should_tokenize() {
  assert_token_stream!(
    TrinoDialect,
    "->",
    r#"(Arrow "->")
(Eof "")"#
  );
}
