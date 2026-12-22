use super::*;

#[test]
fn postgres__drop_domain__without_if_exists__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP DOMAIN positive_int",
    r#"(DropDomainStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordDomain "DOMAIN")
  (Whitespace " ")
  (Identifier "positive_int"))"#
  );
}

#[test]
fn postgres__drop_domain__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP DOMAIN IF EXISTS us_postal_code",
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
  (Identifier "us_postal_code"))"#
  );
}

#[test]
fn postgres__drop_domain__cascade__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP DOMAIN IF EXISTS mytype CASCADE",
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
  (Identifier "mytype")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}

#[test]
fn postgres__drop_domain__multi__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP DOMAIN d1, d2 RESTRICT",
    r#"(ErrorNode
  (Comma ",")
  (Whitespace " ")
  (Identifier "d2")
  (Whitespace " ")
  (KeywordRestrict "RESTRICT"))"#
  );
}
