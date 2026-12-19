use super::*;

#[test]
fn tsql__commands__create_service__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE SERVICE [s1] ON QUEUE dbo.q1 ([c1])",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordService "SERVICE")
  (Whitespace " ")
  (Identifier "[s1]")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordQueue "QUEUE")
  (TableReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "q1"))
  (Whitespace " ")
  (LParen "(")
  (Identifier "[c1]")
  (RParen ")"))"#
  );
}
