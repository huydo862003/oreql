use super::*;

#[test]
fn base__drop_table__basic__should_parse() {
  assert_tree!(
    "DROP TABLE t",
    r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn base__drop_table__with_if_exists__should_parse() {
  assert_tree!(
    "DROP TABLE IF EXISTS t",
    r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn base__drop_table__with_cascade__should_parse() {
  assert_tree!(
    "DROP TABLE t CASCADE",
    r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}

/// DROP TABLE RESTRICT - ISO SQL F031-13
#[test]
fn base__drop_table__with_restrict__should_parse() {
  assert_tree!(
    "DROP TABLE t RESTRICT",
    r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordRestrict "RESTRICT")))"#
  );
}
