use super::*;

/// ALTER FUNCTION OWNER TO - ownership transfer
#[test]
fn base__alter_function__owner_to__should_parse() {
  assert_tree!(
    "ALTER FUNCTION my_func OWNER TO alice",
    r#"(AlterFunctionStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "my_func")
  (AlterOwnerToClause
    (Whitespace " ")
    (KeywordOwner "OWNER")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "alice")))"#
  );
}
