use super::*;

/// ALTER DOMAIN: set default value (SQL standard DDL, ISO 9075)
#[test]
fn base__alter_domain__set_default__should_parse() {
  assert_tree!(
    "ALTER DOMAIN rating_type SET DEFAULT 0",
    r#"(AlterDomainStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDomain "DOMAIN")
  (Whitespace " ")
  (Identifier "rating_type")
  (AlterDomainSetDefaultClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordDefault "DEFAULT")
    (NumberLiteral
      (Whitespace " ")
      (Number "0"))))"#
  );
}

#[test]
fn base__alter_domain__set_default_string__should_parse() {
  assert_tree!(
    "ALTER DOMAIN status_type SET DEFAULT 'active'",
    r#"(AlterDomainStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDomain "DOMAIN")
  (Whitespace " ")
  (Identifier "status_type")
  (AlterDomainSetDefaultClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordDefault "DEFAULT")
    (StringLiteral
      (Whitespace " ")
      (String "'active'"))))"#
  );
}

#[test]
fn base__alter_domain__set_default_null__should_parse() {
  assert_tree!(
    "ALTER DOMAIN optional_int SET DEFAULT NULL",
    r#"(AlterDomainStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDomain "DOMAIN")
  (Whitespace " ")
  (Identifier "optional_int")
  (AlterDomainSetDefaultClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordDefault "DEFAULT")
    (NullLiteral
      (Whitespace " ")
      (KeywordNull "NULL"))))"#
  );
}
