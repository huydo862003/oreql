use super::*;

/// Tests that logical AND operator is tokenized as DAmp
#[test]
fn mysql__logical_and__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "&&",
    r#"(DAmp "&&")
(Eof "")"#
  );
}

/// Tests that logical OR operator is tokenized as DPipe
#[test]
fn mysql__logical_or__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "||",
    r#"(DPipe "||")
(Eof "")"#
  );
}

/* assignment */

/// Tests that the assignment operator is tokenized as ColonEq
#[test]
fn mysql__assignment_operator__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    ":=",
    r#"(ColonEq ":=")
(Eof "")"#
  );
}

/* bitwise */
