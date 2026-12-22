use super::*;

/// SIGNAL condition_name - ISO SQL condition handling
#[test]
fn postgres__signal__simple__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SIGNAL my_error",
    r#"(ErrorNode
  (Identifier "SIGNAL")
  (Whitespace " ")
  (Identifier "my_error"))"#
  );
}

/// SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'error' - ISO SQL
#[test]
fn postgres__signal__with_set__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SIGNAL SQLSTATE SET MESSAGE_TEXT = 'error msg'",
    r#"(ErrorNode
  (Identifier "SIGNAL")
  (Whitespace " ")
  (Identifier "SQLSTATE")
  (Whitespace " ")
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "MESSAGE_TEXT")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (String "'error msg'"))"#
  );
}

/// RESIGNAL - ISO SQL condition re-raise with no args
#[test]
fn postgres__resignal__no_args__should_parse() {
  assert_tree!(
    PostgresDialect,
    "RESIGNAL",
    r#"(ErrorNode
  (Identifier "RESIGNAL"))"#
  );
}

/// RESIGNAL with condition name - ISO SQL
#[test]
fn postgres__resignal__with_condition__should_parse() {
  assert_tree!(
    PostgresDialect,
    "RESIGNAL my_error",
    r#"(ErrorNode
  (Identifier "RESIGNAL")
  (Whitespace " ")
  (Identifier "my_error"))"#
  );
}

/// RESIGNAL with SET clause - ISO SQL
#[test]
fn postgres__resignal__with_set__should_parse() {
  assert_tree!(
    PostgresDialect,
    "RESIGNAL SET MESSAGE_TEXT = 'rethrown'",
    r#"(ErrorNode
  (Identifier "RESIGNAL")
  (Whitespace " ")
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "MESSAGE_TEXT")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (String "'rethrown'"))"#
  );
}
