use super::*;

/// CREATE ASSERTION name CHECK (condition) - ISO SQL
#[test]
fn postgres__create_assertion__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE ASSERTION my_assert CHECK (x > 0)",
    r#"(ErrorNode
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (Identifier "ASSERTION")
  (Whitespace " ")
  (Identifier "my_assert")
  (Whitespace " ")
  (KeywordCheck "CHECK")
  (Whitespace " ")
  (LParen "(")
  (Identifier "x")
  (Whitespace " ")
  (Gt ">")
  (Whitespace " ")
  (Number "0")
  (RParen ")"))"#
  );
}

/// CREATE ASSERTION with DEFERRABLE - ISO SQL
#[test]
fn postgres__create_assertion__deferrable__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE ASSERTION my_assert CHECK (1 = 1) DEFERRABLE",
    r#"(ErrorNode
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (Identifier "ASSERTION")
  (Whitespace " ")
  (Identifier "my_assert")
  (Whitespace " ")
  (KeywordCheck "CHECK")
  (Whitespace " ")
  (LParen "(")
  (Number "1")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (Number "1")
  (RParen ")")
  (Whitespace " ")
  (KeywordDeferrable "DEFERRABLE"))"#
  );
}

/// CREATE ASSERTION with NOT DEFERRABLE - ISO SQL
#[test]
fn postgres__create_assertion__not_deferrable__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE ASSERTION my_assert CHECK (1 = 1) NOT DEFERRABLE",
    r#"(ErrorNode
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (Identifier "ASSERTION")
  (Whitespace " ")
  (Identifier "my_assert")
  (Whitespace " ")
  (KeywordCheck "CHECK")
  (Whitespace " ")
  (LParen "(")
  (Number "1")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (Number "1")
  (RParen ")")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordDeferrable "DEFERRABLE"))"#
  );
}

/// DROP ASSERTION - ISO SQL
#[test]
fn postgres__drop_assertion__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP ASSERTION my_assert",
    r#"(ErrorNode
  (KeywordDrop "DROP")
  (ErrorNode
    (Whitespace " ")
    (Identifier "ASSERTION")
    (Whitespace " ")
    (Identifier "my_assert")))"#
  );
}
