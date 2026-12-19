use super::*;

#[test]
fn base__drop_table__should_parse() {
  assert_tree!(
    "DROP TABLE t",
    r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t")))"#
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
  (TableReference
    (Whitespace " ")
    (Identifier "t")))"#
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
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}
