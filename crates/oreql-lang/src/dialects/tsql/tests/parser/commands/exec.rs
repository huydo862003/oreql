use super::*;

/// T-SQL EXECUTE procedure with named parameter
#[test]
fn tsql__execute__named_params__should_parse() {
  assert_tree!(
    TsqlDialect,
    "EXEC p @x = 1",
    r#"(ExecStatement
  (KeywordExec "EXEC")
  (Whitespace " ")
  (Identifier "p")
  (BinaryExpression
    (PositionalParameter
      (Whitespace " ")
      (Parameter "@x"))
    (Operator
      (Whitespace " ")
      (Eq "="))
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))))"#
  );
}

#[test]
fn tsql__exec__procedure__should_parse() {
  assert_tree!(
    TsqlDialect,
    "EXEC dbo.usp_get_user 1",
    r#"(ExecStatement
  (KeywordExec "EXEC")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "usp_get_user"))
  (NumberLiteral
    (Whitespace " ")
    (Number "1")))"#
  );
}

#[test]
fn tsql__exec__execute_keyword__should_parse() {
  assert_tree!(
    TsqlDialect,
    "EXECUTE dbo.usp_get_user 1",
    r#"(ExecStatement
  (KeywordExecute "EXECUTE")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "usp_get_user"))
  (NumberLiteral
    (Whitespace " ")
    (Number "1")))"#
  );
}
