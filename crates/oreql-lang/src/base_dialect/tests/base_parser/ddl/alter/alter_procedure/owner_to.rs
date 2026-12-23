use super::*;

/// ALTER PROCEDURE OWNER TO - ownership transfer
#[test]
fn base__alter_procedure__owner_to__should_parse() {
  assert_tree!(
    "ALTER PROCEDURE my_proc OWNER TO alice",
    r#"(AlterProcedureStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "my_proc")
  (AlterOwnerToClause
    (Whitespace " ")
    (KeywordOwner "OWNER")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "alice")))"#
  );
}
