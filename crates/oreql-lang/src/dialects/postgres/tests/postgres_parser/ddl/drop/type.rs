use super::*;

/// DROP TYPE basic
#[test]
fn postgres__drop_type__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP TYPE t",
    r#"(DropTypeStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordType "TYPE")
  (TypeReference
    (Whitespace " ")
    (Identifier "t")))"#
  );
}

/// DROP TYPE IF EXISTS CASCADE
#[test]
fn postgres__drop_type__if_exists_cascade__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP TYPE IF EXISTS t CASCADE",
    r#"(DropTypeStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordType "TYPE")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (TypeReference
    (Whitespace " ")
    (Identifier "t"))
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}
