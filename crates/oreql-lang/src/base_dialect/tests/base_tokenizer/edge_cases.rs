use super::*;

/// Empty input produces only EOF
#[test]
fn base__empty_source__basic__should_parse() {
  assert_token_stream!("", r#"(Eof "")"#);
}

/// Only whitespace
#[test]
fn base__only_whitespace__basic__should_parse() {
  assert_token_stream!(
    "   ",
    r#"(Whitespace "   ")
(Eof "")"#
  );
}

/// Only a line comment
#[test]
fn base__only_line_comment__basic__should_parse() {
  assert_token_stream!(
    "-- just a comment",
    r#"(LineComment "-- just a comment")
(Eof "")"#
  );
}

/// Only a block comment
#[test]
fn base__only_block_comment__basic__should_parse() {
  assert_token_stream!(
    "/* only this */",
    r#"(BlockComment "/* only this */")
(Eof "")"#
  );
}

/// Two statements separated by semicolon
#[test]
fn base__multiple_statements__basic__should_parse() {
  assert_token_stream!(
    "SELECT 1; SELECT 2",
    r#"(KeywordSelect "SELECT")
(Whitespace " ")
(Number "1")
(Semicolon ";")
(Whitespace " ")
(KeywordSelect "SELECT")
(Whitespace " ")
(Number "2")
(Eof "")"#
  );
}

/// Full SELECT statement
#[test]
fn base__select_statement__basic__should_parse() {
  assert_token_stream!(
    "SELECT a, b FROM t",
    r#"(KeywordSelect "SELECT")
(Whitespace " ")
(Identifier "a")
(Comma ",")
(Whitespace " ")
(Identifier "b")
(Whitespace " ")
(KeywordFrom "FROM")
(Whitespace " ")
(Identifier "t")
(Eof "")"#
  );
}

/// WHERE clause with comparison
#[test]
fn base__where_clause__basic__should_parse() {
  assert_token_stream!(
    "WHERE x > 1",
    r#"(KeywordWhere "WHERE")
(Whitespace " ")
(Identifier "x")
(Whitespace " ")
(Gt ">")
(Whitespace " ")
(Number "1")
(Eof "")"#
  );
}
