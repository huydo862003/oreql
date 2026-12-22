use super::*;

/// ClickHouse -> JSON path operator tokenizes as Arrow
#[test]
fn clickhouse__tokenizer__operators__arrow__should_tokenize() {
  assert_token_stream!(
    ClickhouseDialect,
    "->",
    r#"(Arrow "->")
(Eof "")"#
  );
}
