use super::*;

/// MySQL DELIMITER ;; custom delimiter
#[test]
fn mysql__delimiter__double_semicolon__should_parse() {
  assert_token_stream_custom_delimiter!(
    MysqlDialect,
    "DELIMITER ;;\nSELECT 1;;\nDELIMITER ;\nSELECT 2;",
    &["DELIMITER"],
    r#"(DelimiterLine "DELIMITER ;;")
(Newline "\n")
(KeywordSelect "SELECT")
(Whitespace " ")
(Number "1")
(CustomStatementDelimiter ";;")
(Newline "\n")
(DelimiterLine "DELIMITER ;")
(Newline "\n")
(KeywordSelect "SELECT")
(Whitespace " ")
(Number "2")
(Semicolon ";")
(Eof "")"#
  );
}

/// MySQL DELIMITER // custom delimiter
#[test]
fn mysql__delimiter__double_slash__should_parse() {
  assert_token_stream_custom_delimiter!(
    MysqlDialect,
    "DELIMITER //\nSELECT 1; //\nDELIMITER ;\nSELECT 2;",
    &["DELIMITER"],
    r#"(DelimiterLine "DELIMITER //")
(Newline "\n")
(KeywordSelect "SELECT")
(Whitespace " ")
(Number "1")
(Semicolon ";")
(Whitespace " ")
(CustomStatementDelimiter "//")
(Newline "\n")
(DelimiterLine "DELIMITER ;")
(Newline "\n")
(KeywordSelect "SELECT")
(Whitespace " ")
(Number "2")
(Semicolon ";")
(Eof "")"#
  );
}

/// MySQL DELIMITER used with stored procedure body
#[test]
fn mysql__delimiter__with_procedure_body__should_parse() {
  assert_token_stream_custom_delimiter!(
    MysqlDialect,
    "DELIMITER $$\nSELECT 1; SELECT 2;$$\nDELIMITER ;",
    &["DELIMITER"],
    r#"(DelimiterLine "DELIMITER $$")
(Newline "\n")
(KeywordSelect "SELECT")
(Whitespace " ")
(Number "1")
(Semicolon ";")
(Whitespace " ")
(KeywordSelect "SELECT")
(Whitespace " ")
(Number "2")
(Semicolon ";")
(CustomStatementDelimiter "$$")
(Newline "\n")
(DelimiterLine "DELIMITER ;")
(Eof "")"#
  );
}

/// MySQL DELIMITER directive enabled in default MysqlDialect tokenizer config
#[test]
fn mysql__delimiter__dialect_config__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "DELIMITER //\nSELECT 1//\nDELIMITER ;\nSELECT 2;",
    r#"(DelimiterLine "DELIMITER //")
(Newline "\n")
(KeywordSelect "SELECT")
(Whitespace " ")
(Number "1")
(CustomStatementDelimiter "//")
(Newline "\n")
(DelimiterLine "DELIMITER ;")
(Newline "\n")
(KeywordSelect "SELECT")
(Whitespace " ")
(Number "2")
(Semicolon ";")
(Eof "")"#
  );
}

/// Identifier starting with DELIMITER does not trigger delimiter directive
#[test]
fn mysql__delimiter__identifier_boundary__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "SELECT delimiter_col",
    r#"(KeywordSelect "SELECT")
(Whitespace " ")
(Identifier "delimiter_col")
(Eof "")"#
  );
}
