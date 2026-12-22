use super::*;

/// DROP DOMAIN (SQL standard DDL)
#[test]
fn base__drop_domain__basic__should_parse() {
  assert_tree!(
    "DROP DOMAIN my_type",
    r#"(DropDomainStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordDomain "DOMAIN")
  (Whitespace " ")
  (Identifier "my_type"))"#
  );
}

/// DROP DOMAIN IF EXISTS
#[test]
fn base__drop_domain__if_exists__should_parse() {
  assert_tree!(
    "DROP DOMAIN IF EXISTS my_type",
    r#"(DropDomainStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordDomain "DOMAIN")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "my_type"))"#
  );
}

#[test]
fn base__drop_domain__cascade__should_parse() {
  assert_tree!(
    "DROP DOMAIN rating CASCADE",
    r#"(DropDomainStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordDomain "DOMAIN")
  (Whitespace " ")
  (Identifier "rating")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}
