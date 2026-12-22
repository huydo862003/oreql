use super::*;

#[test]
fn postgres__drop_table__multi_restrict__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP TABLE t1, t2 RESTRICT",
    r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t1")
  (Comma ",")
  (Whitespace " ")
  (Identifier "t2")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordRestrict "RESTRICT")))"#
  );
}

#[test]
fn postgres__drop_view__multi_restrict__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP VIEW v1, v2 CASCADE",
    r#"(DropViewStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v1")
  (Comma ",")
  (Whitespace " ")
  (Identifier "v2")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}

#[test]
fn postgres__drop_view__multi_restrict2__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP VIEW v1, v2 RESTRICT",
    r#"(DropViewStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v1")
  (Comma ",")
  (Whitespace " ")
  (Identifier "v2")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordRestrict "RESTRICT")))"#
  );
}
