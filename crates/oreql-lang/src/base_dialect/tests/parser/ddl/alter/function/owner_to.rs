use super::*;

/// ALTER FUNCTION OWNER TO: ownership transfer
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

#[test]
fn base__alter_function__owner_to_role__should_parse() {
  assert_tree!(
    "ALTER FUNCTION calc_tax OWNER TO admin",
    r#"(AlterFunctionStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "calc_tax")
  (AlterOwnerToClause
    (Whitespace " ")
    (KeywordOwner "OWNER")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "admin")))"#
  );
}

#[test]
fn base__alter_function__owner_to_current__should_parse() {
  assert_tree!(
    "ALTER FUNCTION sales.get_price OWNER TO bob",
    r#"(AlterFunctionStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (DotExpression
    (Whitespace " ")
    (Identifier "sales")
    (Dot ".")
    (Identifier "get_price"))
  (AlterOwnerToClause
    (Whitespace " ")
    (KeywordOwner "OWNER")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "bob")))"#
  );
}
