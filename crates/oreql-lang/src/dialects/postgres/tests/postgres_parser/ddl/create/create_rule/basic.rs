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
  (TableReference
    (Whitespace " ")
    (Identifier "audit_log"))
  (Whitespace " ")
  (KeywordDo "DO")
  (Whitespace " ")
  (KeywordInstead "INSTEAD")
  (Whitespace " ")
  (KeywordNothing "NOTHING"))"#
  );
}
