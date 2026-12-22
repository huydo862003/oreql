use super::*;

/// DROP SCHEMA CASCADE
#[test]
fn postgres__drop_schema__cascade__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP SCHEMA s CASCADE",
    r#"(DropSchemaStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "s")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}

/// DROP SCHEMA IF EXISTS CASCADE
#[test]
fn postgres__drop_schema__if_exists_cascade__should_parse() {
  assert_tree!(
    PostgresDialect,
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
fn postgres__drop_schema__multi__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP SCHEMA IF EXISTS s1, s2 CASCADE",
    r#"(ErrorNode
  (Comma ",")
  (Whitespace " ")
  (Identifier "s2")
  (Whitespace " ")
  (KeywordCascade "CASCADE"))"#
  );
}
