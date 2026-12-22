use super::*;

/// Databricks ->> JSON path operator tokenizes as DArrow
#[test]
fn databricks__tokenizer__operators__darrow__should_tokenize() {
  assert_token_stream!(
    DatabricksDialect,
    "->>",
    r#"(DArrow "->>")
(Eof "")"#
  );
}
