use super::*;

#[test]
fn base__create_ordering__full__should_parse() {
  assert_tree!(
    "CREATE ORDERING FOR mytype ORDER FULL BY RELATIVE WITH my_func",
    r#"(CreateOrderingStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOrdering "ORDERING")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "mytype")
  (Whitespace " ")
  (Identifier "ORDER")
  (Whitespace " ")
  (KeywordFull "FULL")
  (Whitespace " ")
  (KeywordBy "BY")
  (Whitespace " ")
  (KeywordRelative "RELATIVE")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (Identifier "my_func"))"#
  );
}

#[test]
fn base__create_ordering__minimal__should_parse() {
  assert_tree!(
    "CREATE ORDERING FOR mytype",
    r#"(CreateOrderingStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOrdering "ORDERING")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "mytype"))"#
  );
}

#[test]
fn base__drop_ordering__cascade__should_parse() {
  assert_tree!(
    "DROP ORDERING FOR mytype CASCADE",
    r#"(DropOrderingStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordOrdering "ORDERING")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "mytype")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}

#[test]
fn base__drop_ordering__restrict__should_parse() {
  assert_tree!(
    "DROP ORDERING FOR mytype RESTRICT",
    r#"(DropOrderingStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordOrdering "ORDERING")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "mytype")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordRestrict "RESTRICT")))"#
  );
}

#[test]
fn base__create_translation__full__should_parse() {
  assert_tree!(
    "CREATE TRANSLATION my_trans FOR latin1 TO utf8 FROM identity_trans",
    r#"(CreateTranslationStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTranslation "TRANSLATION")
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
fn base__drop_translation__restrict__should_parse() {
  assert_tree!(
    "DROP TRANSLATION my_trans RESTRICT",
    r#"(DropTranslationStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTranslation "TRANSLATION")
  (Whitespace " ")
  (Identifier "my_trans")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordRestrict "RESTRICT")))"#
  );
}

#[test]
fn base__create_transform__from_and_to__should_parse() {
  assert_tree!(
    "CREATE TRANSFORM FOR mytype SQL (FROM SQL WITH FUNCTION from_func, TO SQL WITH FUNCTION to_func)",
    r#"(CreateTransformStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTransform "TRANSFORM")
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
fn base__drop_transform__all__should_parse() {
  assert_tree!(
    "DROP TRANSFORM ALL FOR mytype",
    r#"(DropTransformStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTransform "TRANSFORM")
  (Whitespace " ")
  (KeywordAll "ALL")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "mytype"))"#
  );
}

#[test]
fn base__drop_transform__for_language__should_parse() {
  assert_tree!(
    "DROP TRANSFORM FOR LANGUAGE SQL FOR mytype",
    r#"(DropTransformStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTransform "TRANSFORM")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "SQL")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "mytype"))"#
  );
}
