use super::*;

/// SIGNAL condition_name - ISO SQL condition handling
#[test]
fn base__signal__simple__should_parse() {
  assert_tree!(
    "SIGNAL my_error",
    r#"(SignalStatement
  (KeywordSignal "SIGNAL")
  (Whitespace " ")
  (Identifier "my_error"))"#
  );
}

/// SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'error' - ISO SQL
#[test]
fn base__signal__with_set__should_parse() {
  assert_tree!(
    "SIGNAL SQLSTATE SET MESSAGE_TEXT = 'error msg'",
    r#"(SignalStatement
  (KeywordSignal "SIGNAL")
  (Whitespace " ")
  (Identifier "SQLSTATE")
  (Whitespace " ")
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "MESSAGE_TEXT")
  (Whitespace " ")
  (Eq "=")
  (StringLiteral
    (Whitespace " ")
    (String "'error msg'")))"#
  );
}

/// RESIGNAL - ISO SQL condition re-raise with no args
#[test]
fn base__resignal__no_args__should_parse() {
  assert_tree!(
    "RESIGNAL",
    r#"(ResignalStatement
  (KeywordResignal "RESIGNAL"))"#
  );
}

/// RESIGNAL with condition name - ISO SQL
#[test]
fn base__resignal__with_condition__should_parse() {
  assert_tree!(
    "RESIGNAL my_error",
    r#"(ResignalStatement
  (KeywordResignal "RESIGNAL")
  (Whitespace " ")
  (Identifier "my_error"))"#
  );
}

/// RESIGNAL with SET clause - ISO SQL
#[test]
fn base__resignal__with_set__should_parse() {
  assert_tree!(
    "RESIGNAL SET MESSAGE_TEXT = 'rethrown'",
    r#"(ResignalStatement
  (KeywordResignal "RESIGNAL")
  (Whitespace " ")
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "MESSAGE_TEXT")
  (Whitespace " ")
  (Eq "=")
  (StringLiteral
    (Whitespace " ")
    (String "'rethrown'")))"#
  );
}
