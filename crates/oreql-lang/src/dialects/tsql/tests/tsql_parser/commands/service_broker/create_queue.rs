use super::*;

#[test]
fn tsql__commands__create_queue__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE QUEUE dbo.q1 WITH STATUS = ON, RETENTION = OFF",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordQueue "QUEUE")
  (TableReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "q1"))
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "STATUS")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (Whitespace " ")
      (KeywordOn "ON"))
    (Comma ",")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "RETENTION")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (Whitespace " ")
      (Identifier "OFF"))))"#
  );
}
