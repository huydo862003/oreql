use super::*;

#[test]
fn mysql__execute__prepared_no_args__should_parse() {
  assert_tree!(
    MysqlDialect,
    "EXECUTE stmt",
    r#"(ExecuteStatement
  (KeywordExecute "EXECUTE")
  (Whitespace " ")
  (Identifier "stmt"))"#
  );
}

#[test]
fn mysql__execute__prepared_using_values__should_parse() {
  assert_tree!(
    MysqlDialect,
    "EXECUTE stmt USING 1, 2",
    r#"(ExecuteStatement
  (KeywordExecute "EXECUTE")
  (Whitespace " ")
  (Identifier "stmt")
  (Whitespace " ")
  (KeywordUsing "USING")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2")))"#
  );
}

#[test]
fn mysql__execute__with_param__should_parse() {
  assert_tree!(
    MysqlDialect,
    "EXECUTE stmt USING @a",
    r#"(ExecuteStatement
  (KeywordExecute "EXECUTE")
  (Whitespace " ")
  (Identifier "stmt")
  (Whitespace " ")
  (KeywordUsing "USING")
  (UnaryExpression
    (Operator
      (Whitespace " ")
      (At "@"))
    (Identifier "a")))"#
  );
}
