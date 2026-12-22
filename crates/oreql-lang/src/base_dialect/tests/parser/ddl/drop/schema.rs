use super::*;

#[test]
fn base__drop_schema__with_if_exists_and_cascade__should_parse() {
  assert_tree!(
    "DROP SCHEMA IF EXISTS s CASCADE",
    r#"(DropSchemaStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "s")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}

#[test]
fn base__drop_schema__other__should_parse() {
  assert_tree!(
    "DROP SCHEMA private",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordPrivate "private"))"#
  );
}

#[test]
fn base__drop_schema__if_exists_cascade__should_parse() {
  assert_tree!(
    "DROP SCHEMA IF EXISTS old_schema CASCADE",
    r#"(DropSchemaStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "old_schema")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}
