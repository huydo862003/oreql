use super::*;

#[test]
fn base__drop_type__with_if_exists_and_cascade__should_parse() {
  assert_tree!(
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
