use super::*;

#[test]
fn postgres__create_rule__do_instead_nothing__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE RULE no_insert AS ON INSERT TO audit_log DO INSTEAD NOTHING",
    r#"(CreateRuleStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordRule "RULE")
  (Whitespace " ")
  (Identifier "no_insert")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "audit_log")
  (Whitespace " ")
  (KeywordDo "DO")
  (Whitespace " ")
  (KeywordInstead "INSTEAD")
  (Whitespace " ")
  (KeywordNothing "NOTHING"))"#
  );
}

#[test]
fn postgres__create_rule__do_instead_select__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE RULE log_update AS ON UPDATE TO t DO ALSO INSERT INTO audit VALUES (now())",
    r#"(CreateRuleStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordRule "RULE")
  (Whitespace " ")
  (Identifier "log_update")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordUpdate "UPDATE")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordDo "DO")
  (Whitespace " ")
  (Identifier "ALSO")
  (InsertStatement
    (Whitespace " ")
    (KeywordInsert "INSERT")
    (IntoClause
      (Whitespace " ")
      (KeywordInto "INTO")
      (Whitespace " ")
      (Identifier "audit"))
    (ValuesClause
      (Whitespace " ")
      (KeywordValues "VALUES")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (CallExpression
          (Identifier "now")
          (LParen "(")
          (RParen ")"))
        (RParen ")")))))"#
  );
}
