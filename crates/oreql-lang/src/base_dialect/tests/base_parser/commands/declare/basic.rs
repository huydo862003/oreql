use super::*;

#[test]
fn base__declare__with_variable__should_parse() {
  assert_tree!(
    "DECLARE x INT DEFAULT 10",
    r#"(DeclareStatement
  (KeywordDeclare "DECLARE")
  (Whitespace " ")
  (Identifier "x")
  (DataType
    (Whitespace " ")
    (KeywordInt "INT"))
  (Whitespace " ")
  (KeywordDefault "DEFAULT")
  (NumberLiteral
    (Whitespace " ")
    (Number "10")))"#
  );
}

#[test]
fn base__declare__with_cursor__should_parse() {
  assert_tree!(
    "DECLARE cur CURSOR FOR SELECT 1",
    r#"(DeclareStatement
  (KeywordDeclare "DECLARE")
  (Whitespace " ")
  (Identifier "cur")
  (Whitespace " ")
  (KeywordCursor "CURSOR")
  (Whitespace " ")
  (KeywordFor "FOR")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}
