use super::*;

/// Trino => named argument operator tokenizes as FatArrow
#[test]
fn trino__tokenizer__operators__fat_arrow__should_tokenize() {
  assert_token_stream!(
    TrinoDialect,
    "=>",
    r#"(FatArrow "=>")
(Eof "")"#
  );
}
