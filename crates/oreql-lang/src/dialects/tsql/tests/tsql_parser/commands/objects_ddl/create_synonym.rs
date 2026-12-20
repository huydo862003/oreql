use super::*;

#[test]
fn tsql__commands__create_synonym__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE SYNONYM dbo.my_syn FOR other_db.dbo.t",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSynonym "SYNONYM")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "my_syn"))
  (Whitespace " ")
  (KeywordFor "FOR")
  (DotExpression
    (Whitespace " ")
    (Identifier "other_db")
    (Dot ".")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t")))"#
  );
}
