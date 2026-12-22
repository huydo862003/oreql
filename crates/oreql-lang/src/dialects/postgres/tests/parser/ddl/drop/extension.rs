use super::*;

#[test]
fn postgres__drop_extension__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP EXTENSION IF EXISTS postgis CASCADE",
    r#"(DropExtensionStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordExtension "EXTENSION")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "postgis")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}

#[test]
fn postgres__drop_extension__multi__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP EXTENSION ext1, ext2",
    r#"(ErrorNode
  (Comma ",")
  (Whitespace " ")
  (Identifier "ext2"))"#
  );
}
