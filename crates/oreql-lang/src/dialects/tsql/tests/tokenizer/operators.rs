use super::*;

// TSQL has << and >> bitwise shift operators
#[test]
fn tsql__tokenizer__operators__bitwise_shift__should_tokenize() {
  assert_token_stream!(
    TsqlDialect,
    "<< >>",
    r#"(DLt "<<")
(Whitespace " ")
(DGt ">>")
(Eof "")"#
  );
}
