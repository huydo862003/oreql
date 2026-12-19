use super::*;

/// Spaces, newline, then more spaces
#[test]
fn base__whitespace_and_newlines() {
  assert_token_stream!(
    "  \n  ",
    r#"(Whitespace "  ")
(Newline "\n")
(Whitespace "  ")
(Eof "")"#
  );
}

/// CRLF is a single newline token
#[test]
fn base__crlf_is_single_newline() {
  assert_token_stream!(
    "\r\n",
    r#"(Newline "\r\n")
(Eof "")"#
  );
}

/// Bare CR without LF
#[test]
fn base__bare_cr_is_newline() {
  assert_token_stream!(
    "\r",
    r#"(Newline "\r")
(Eof "")"#
  );
}

/// Each LF is a separate newline token
#[test]
fn base__multiple_newlines() {
  assert_token_stream!(
    "\n\n",
    r#"(Newline "\n")
(Newline "\n")
(Eof "")"#
  );
}

/// Tabs are whitespace
#[test]
fn base__tabs_as_whitespace() {
  assert_token_stream!(
    "\t\t",
    r#"(Whitespace "\t\t")
(Eof "")"#
  );
}

/// Spaces and tabs merge into one whitespace token
#[test]
fn base__mixed_spaces_and_tabs() {
  assert_token_stream!(
    " \t ",
    r#"(Whitespace " \t ")
(Eof "")"#
  );
}

/// Parentheses
#[test]
fn base__parens() {
  assert_token_stream!(
    "()",
    r#"(LParen "(")
(RParen ")")
(Eof "")"#
  );
}

/// Comma and semicolon punctuation
#[test]
fn base__comma_semicolon() {
  assert_token_stream!(
    ",;",
    r#"(Comma ",")
(Semicolon ";")
(Eof "")"#
  );
}
