use super::*;

#[test]
fn base__mysql_delimiter_double_slash_and_reset__basic__should_parse() {
  assert_token_stream_custom_delimiter!(
    TestDialect,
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

#[test]
fn base__mysql_delimiter_double_semicolon_and_at__basic__should_parse() {
  assert_token_stream_custom_delimiter!(
    TestDialect,
    "DELIMITER ;;\nSELECT 1;;\nDELIMITER @@\nSELECT 2@@\nDELIMITER @\nSELECT 3@",
    &["DELIMITER"],
    r#"(DelimiterLine "DELIMITER ;;")
(Newline "\n")
(KeywordSelect "SELECT")
(Whitespace " ")
(Number "1")
(CustomStatementDelimiter ";;")
(Newline "\n")
(DelimiterLine "DELIMITER @@")
(Newline "\n")
(KeywordSelect "SELECT")
(Whitespace " ")
(Number "2")
(CustomStatementDelimiter "@@")
(Newline "\n")
(DelimiterLine "DELIMITER @")
(Newline "\n")
(KeywordSelect "SELECT")
(Whitespace " ")
(Number "3")
(CustomStatementDelimiter "@")
(Eof "")"#
  );
}

#[test]
fn base__mysql_delimiter_keyword_like_go_and_end__basic__should_parse() {
  assert_token_stream_custom_delimiter!(
    TestDialect,
    "DELIMITER GO\nSELECT 1 GO\nDELIMITER END\nSELECT 2 END",
    &["DELIMITER"],
    r#"(DelimiterLine "DELIMITER GO")
(Newline "\n")
(KeywordSelect "SELECT")
(Whitespace " ")
(Number "1")
(Whitespace " ")
(CustomStatementDelimiter "GO")
(Newline "\n")
(DelimiterLine "DELIMITER END")
(Newline "\n")
(KeywordSelect "SELECT")
(Whitespace " ")
(Number "2")
(Whitespace " ")
(CustomStatementDelimiter "END")
(Eof "")"#
  );
}

#[test]
fn base__delimiter_comment_tokens_double_dash_and_block_comment__basic__should_parse() {
  assert_token_stream_custom_delimiter!(
    TestDialect,
    "DELIMITER --\nSELECT 1--\nDELIMITER /**/\nSELECT 2/**/",
    &["DELIMITER"],
    r#"(DelimiterLine "DELIMITER --")
(Newline "\n")
(KeywordSelect "SELECT")
(Whitespace " ")
(Number "1")
(CustomStatementDelimiter "--")
(Newline "\n")
(DelimiterLine "DELIMITER /**/")
(Newline "\n")
(KeywordSelect "SELECT")
(Whitespace " ")
(Number "2")
(CustomStatementDelimiter "/**/")
(Eof "")"#
  );
}

#[test]
fn base__db2_comment_directive_set_terminator__basic__should_parse() {
  assert_token_stream_custom_delimiter!(
    TestDialect,
    "--#SET TERMINATOR @\nSELECT 1@",
    &["--#SET", "TERMINATOR"],
    r#"(DelimiterLine "--#SET TERMINATOR @")
(Newline "\n")
(KeywordSelect "SELECT")
(Whitespace " ")
(Number "1")
(CustomStatementDelimiter "@")
(Eof "")"#
  );
}

#[test]
fn base__db2_non_directive_hash_comment_is_line_comment__basic__should_parse() {
  assert_token_stream_custom_delimiter!(
    TestDialect,
    "--# just a comment\nSELECT 1;",
    &["--#SET", "TERMINATOR"],
    r#"(LineComment "--# just a comment")
(Newline "\n")
(KeywordSelect "SELECT")
(Whitespace " ")
(Number "1")
(Semicolon ";")
(Eof "")"#
  );
}

#[test]
fn base__oracle_set_sqlterminator_and_regular_set__basic__should_parse() {
  assert_token_stream_custom_delimiter!(
    TestDialect,
    "SET sqlterminator !\nSELECT 1!\nSET sqlterminator ;\nSET x = 1;",
    &["SET", "SQLTERMINATOR"],
    r#"(DelimiterLine "SET sqlterminator !")
(Newline "\n")
(KeywordSelect "SELECT")
(Whitespace " ")
(Number "1")
(CustomStatementDelimiter "!")
(Newline "\n")
(DelimiterLine "SET sqlterminator ;")
(Newline "\n")
(KeywordSet "SET")
(Whitespace " ")
(Identifier "x")
(Whitespace " ")
(Eq "=")
(Whitespace " ")
(Number "1")
(Semicolon ";")
(Eof "")"#
  );
}
