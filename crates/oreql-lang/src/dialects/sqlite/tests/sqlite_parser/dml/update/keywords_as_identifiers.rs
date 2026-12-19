use super::*;

#[test]
fn sqlite__update__keywords_as_identifiers() {
  assert_tree!(
    SqliteDialect,
    "UPDATE absolute SET relative = 1, program = 2",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TableExpression
    (TableReference
      (Whitespace " ")
      (KeywordAbsolute "absolute")))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (Whitespace " ")
      (KeywordRelative "relative")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))
    (Comma ",")
    (BinaryExpression
      (Whitespace " ")
      (KeywordProgram "program")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "2")))))"#
  );
}
