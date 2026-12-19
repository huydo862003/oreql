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
  (SchemaReference
    (Whitespace " ")
    (Identifier "s"))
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
  (SchemaReference
    (Whitespace " ")
    (Identifier "s"))
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}
