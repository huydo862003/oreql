use super::*;

#[test]
fn postgres__alter_type__owner_to__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TYPE address OWNER TO alice",
    r#"(AlterTypeStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "address")
  (AlterOwnerToClause
    (Whitespace " ")
    (KeywordOwner "OWNER")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "alice")))"#
  );
}

#[test]
fn postgres__alter_type__ownership__current_user__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TYPE mytype OWNER TO CURRENT_USER",
    r#"(AlterTypeStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "mytype")
  (AlterOwnerToClause
    (Whitespace " ")
    (KeywordOwner "OWNER")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (KeywordCurrentUser "CURRENT_USER")))"#
  );
}

#[test]
fn postgres__alter_type__ownership__schema_qualified__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TYPE myschema.mytype OWNER TO new_owner",
    r#"(AlterTypeStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordType "TYPE")
  (DotExpression
    (Whitespace " ")
    (Identifier "myschema")
    (Dot ".")
    (Identifier "mytype"))
  (AlterOwnerToClause
    (Whitespace " ")
    (KeywordOwner "OWNER")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new_owner")))"#
  );
}
