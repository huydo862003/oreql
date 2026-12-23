use super::*;

#[test]
fn postgres__alter_sequence__owned_by__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER SEQUENCE seq1 OWNED BY t.id",
    r#"(AlterSequenceStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "seq1")
  (AlterSequenceOwnedByClause
    (Whitespace " ")
    (KeywordOwned "OWNED")
    (Whitespace " ")
    (KeywordBy "BY")
    (DotExpression
      (Whitespace " ")
      (Identifier "t")
      (Dot ".")
      (Identifier "id"))))"#
  );
}

#[test]
fn postgres__alter_sequence__set_schema__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER SEQUENCE seq1 SET SCHEMA newschema",
    r#"(AlterSequenceStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "seq1")
  (AlterSetSchemaClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordSchema "SCHEMA")
    (Whitespace " ")
    (Identifier "newschema")))"#
  );
}

#[test]
fn postgres__alter_sequence__owner_to__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER SEQUENCE seq1 OWNER TO alice",
    r#"(AlterSequenceStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "seq1")
  (AlterOwnerToClause
    (Whitespace " ")
    (KeywordOwner "OWNER")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "alice")))"#
  );
}
