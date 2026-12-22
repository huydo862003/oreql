use super::*;

#[test]
fn postgres__drop_view__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP VIEW v",
    r#"(DropViewStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v"))"#
  );
}

#[test]
fn postgres__drop_view__if_exists_restrict__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP VIEW IF EXISTS v RESTRICT",
    r#"(DropViewStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordView "VIEW")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "v")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordRestrict "RESTRICT")))"#
  );
}

#[test]
fn postgres__drop_view__cascade__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP VIEW IF EXISTS v CASCADE",
    r#"(DropViewStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordView "VIEW")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "v")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}
