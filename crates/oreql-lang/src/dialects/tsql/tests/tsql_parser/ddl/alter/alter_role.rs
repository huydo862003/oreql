use super::*;

#[test]
fn tsql__alter_role__add_member__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER ROLE admin ADD MEMBER alice",
    r#"(AlterObjectStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (Whitespace " ")
  (Identifier "admin")
  (Whitespace " ")
  (KeywordAdd "ADD")
  (Whitespace " ")
  (KeywordMember "MEMBER")
  (Whitespace " ")
  (Identifier "alice"))"#
  );
}

#[test]
fn tsql__alter_role__drop_member__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER ROLE admin DROP MEMBER alice",
    r#"(AlterObjectStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (Whitespace " ")
  (Identifier "admin")
  (Whitespace " ")
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordMember "MEMBER")
  (Whitespace " ")
  (Identifier "alice"))"#
  );
}

#[test]
fn tsql__alter_role__rename__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER ROLE admin WITH NAME = newrole",
    r#"(AlterObjectStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (Whitespace " ")
  (Identifier "admin")
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "NAME")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (Whitespace " ")
      (Identifier "newrole"))))"#
  );
}
