use super::*;

/// Spaces, newline, then more spaces
#[test]
fn whitespace_and_newlines() {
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
fn crlf_is_single_newline() {
  assert_token_stream!(
    "\r\n",
    r#"(Newline "\r\n")
(Eof "")"#
  );
}

/// Bare CR without LF
#[test]
fn bare_cr_is_newline() {
  assert_token_stream!(
    "\r",
    r#"(Newline "\r")
(Eof "")"#
  );
}

/// Each LF is a separate newline token
#[test]
fn multiple_newlines() {
  assert_token_stream!(
    "\n\n",
    r#"(Newline "\n")
(Newline "\n")
(Eof "")"#
  );
}

/// Tabs are whitespace
#[test]
fn tabs_as_whitespace() {
  assert_token_stream!(
    "\t\t",
    r#"(Whitespace "\t\t")
(Eof "")"#
  );
}

/// Spaces and tabs merge into one whitespace token
#[test]
fn mixed_spaces_and_tabs() {
  assert_token_stream!(
    " \t ",
    r#"(Whitespace " \t ")
(Eof "")"#
  );
}

/// Parentheses
#[test]
fn parens() {
  assert_token_stream!(
    "()",
    r#"(LParen "(")
(RParen ")")
(Eof "")"#
  );
}

/// Comma and semicolon punctuation
#[test]
fn comma_semicolon() {
  assert_token_stream!(
    ",;",
    r#"(Comma ",")
(Semicolon ";")
(Eof "")"#
  );
}
