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
