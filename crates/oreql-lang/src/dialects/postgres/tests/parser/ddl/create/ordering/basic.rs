use super::*;

#[test]
fn postgres__create_ordering__minimal__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE ORDERING FOR mytype",
    r#"(ErrorNode
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (Identifier "ORDERING")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "mytype"))"#
  );
}

#[test]
fn postgres__drop_ordering__cascade__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP ORDERING FOR mytype CASCADE",
    r#"(ErrorNode
  (KeywordDrop "DROP")
  (ErrorNode
    (Whitespace " ")
    (Identifier "ORDERING")
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (Identifier "mytype")
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}

#[test]
fn postgres__create_translation__full__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TRANSLATION my_trans FOR latin1 TO utf8 FROM identity_trans",
    r#"(ErrorNode
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (Identifier "TRANSLATION")
  (Whitespace " ")
  (Identifier "my_trans")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "latin1")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "utf8")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "identity_trans"))"#
  );
}

#[test]
fn postgres__drop_translation__restrict__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP TRANSLATION my_trans RESTRICT",
    r#"(ErrorNode
  (KeywordDrop "DROP")
  (ErrorNode
    (Whitespace " ")
    (Identifier "TRANSLATION")
    (Whitespace " ")
    (Identifier "my_trans")
    (Whitespace " ")
    (KeywordRestrict "RESTRICT")))"#
  );
}

#[test]
fn postgres__create_transform__from_and_to__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TRANSFORM FOR mytype SQL (FROM SQL WITH FUNCTION from_func, TO SQL WITH FUNCTION to_func)",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "mytype")
  (Whitespace " ")
  (Identifier "SQL")
  (Whitespace " ")
  (LParen "(")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "SQL")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "from_func")
  (Comma ",")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "SQL")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "to_func")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__drop_transform__all__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP TRANSFORM ALL FOR mytype",
    r#"(ErrorNode
  (KeywordDrop "DROP")
  (ErrorNode
    (Whitespace " ")
    (Identifier "TRANSFORM")
    (Whitespace " ")
    (KeywordAll "ALL")
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (Identifier "mytype")))"#
  );
}
