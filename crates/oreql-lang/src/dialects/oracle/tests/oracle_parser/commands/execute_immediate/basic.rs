use super::*;

#[test]
fn oracle__execute__immediate__should_parse() {
  assert_tree!(
    OracleDialect,
    "EXECUTE IMMEDIATE 'SELECT 1 FROM dual'",
    r#"(ExecuteStatement
  (KeywordExecute "EXECUTE")
  (Whitespace " ")
  (KeywordImmediate "IMMEDIATE")
  (StringLiteral
    (Whitespace " ")
    (String "'SELECT 1 FROM dual'")))"#
  );
}

#[test]
fn oracle__execute_immediate__into__should_parse() {
  assert_tree!(
    OracleDialect,
    "EXECUTE IMMEDIATE 'SELECT name FROM t WHERE id = :1' INTO v_name USING v_id",
    r#"(ExecuteStatement
  (KeywordExecute "EXECUTE")
  (Whitespace " ")
  (KeywordImmediate "IMMEDIATE")
  (StringLiteral
    (Whitespace " ")
    (String "'SELECT name FROM t WHERE id = :1'"))
  (Whitespace " ")
  (KeywordInto "INTO")
  (Whitespace " ")
  (Identifier "v_name")
  (Whitespace " ")
  (KeywordUsing "USING")
  (Whitespace " ")
  (Identifier "v_id"))"#
  );
}
