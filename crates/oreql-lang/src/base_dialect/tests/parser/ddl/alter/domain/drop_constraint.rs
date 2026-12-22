use super::*;

/// ALTER DOMAIN: drop named constraint with CASCADE
#[test]
fn base__alter_domain__drop_constraint__should_parse() {
  assert_tree!(
    "ALTER DOMAIN rating DROP CONSTRAINT valid_rating CASCADE",
    r#"(AlterDomainStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDomain "DOMAIN")
  (Whitespace " ")
  (Identifier "rating")
  (AlterDomainDropConstraintClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "valid_rating")
    (DropBehaviorClause
      (Whitespace " ")
      (KeywordCascade "CASCADE"))))"#
  );
}

#[test]
fn base__alter_domain__drop_constraint_restrict__should_parse() {
  assert_tree!(
    "ALTER DOMAIN rating DROP CONSTRAINT valid_rating RESTRICT",
    r#"(AlterDomainStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDomain "DOMAIN")
  (Whitespace " ")
  (Identifier "rating")
  (AlterDomainDropConstraintClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "valid_rating")
    (DropBehaviorClause
      (Whitespace " ")
      (KeywordRestrict "RESTRICT"))))"#
  );
}
