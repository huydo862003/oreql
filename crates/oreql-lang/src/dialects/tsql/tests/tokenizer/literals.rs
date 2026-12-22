use super::*;

#[test]
fn tsql__tokenizer__hex_and_temp_tables__should_tokenize() {
  assert_token_stream!(
    TsqlDialect,
    "0xDEADBEEF #temp ##global_temp",
    r###"(HexString "0xDEADBEEF")
(Whitespace " ")
(Identifier "#temp")
(Whitespace " ")
(Identifier "##global_temp")
(Eof "")"###
  );
}

#[test]
fn tsql__tokenizer__integer__should_tokenize() {
  assert_token_stream!(
    TsqlDialect,
    "42",
    "(Number \"42\")
(Eof \"\")"
  );
}

#[test]
fn tsql__tokenizer__decimal__should_tokenize() {
  assert_token_stream!(
    TsqlDialect,
    "3.14",
    "(Number \"3.14\")
(Eof \"\")"
  );
}
