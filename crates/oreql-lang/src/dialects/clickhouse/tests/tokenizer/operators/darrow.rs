use super::*;

/// ClickHouse ->> JSON path operator tokenizes as DArrow
#[test]
fn clickhouse__tokenizer__operators__darrow__should_tokenize() {
  assert_token_stream!(
    ClickhouseDialect,
    "->>",
    r#"(DArrow "->>")
(Eof "")"#
  );
}
