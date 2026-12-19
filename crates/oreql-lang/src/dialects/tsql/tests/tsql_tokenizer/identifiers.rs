use super::*;

#[test]
fn tsql__tokenizer__bracketed_identifier__should_tokenize() {
  assert_token_stream!(
    TsqlDialect,
    "[My Column]",
    r#"(Identifier "[My Column]")
(Eof "")"#
  );
}

#[test]
fn tsql__tokenizer__local_and_global_variables__should_tokenize() {
  assert_token_stream!(
    TsqlDialect,
    "@x @@ROWCOUNT",
    r#"(Parameter "@x")
(Whitespace " ")
(Parameter "@@ROWCOUNT")
(Eof "")"#
  );
}

#[test]
fn tsql__tokenizer__batch_delimiter_go__should_tokenize() {
  assert_token_stream!(
    TsqlDialect,
    "GO go GOTO GOOD",
    r#"(CustomBatchDelimiter "GO")
(Whitespace " ")
(CustomBatchDelimiter "go")
(Whitespace " ")
(Identifier "GOTO")
(Whitespace " ")
(Identifier "GOOD")
(Eof "")"#
  );
}
