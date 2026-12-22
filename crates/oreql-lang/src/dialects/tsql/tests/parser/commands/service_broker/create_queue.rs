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
  (DotExpression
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

#[test]
fn tsql__commands__service_broker__create_queue__schema_qualified__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE QUEUE sales.q_orders WITH STATUS = ON, POISON_MESSAGE_HANDLING (STATUS = OFF)",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordQueue "QUEUE")
  (DotExpression
    (Whitespace " ")
    (Identifier "sales")
    (Dot ".")
    (Identifier "q_orders"))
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
    (Whitespace " ")
    (Identifier "POISON_MESSAGE_HANDLING")
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "STATUS")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (Whitespace " ")
      (Identifier "OFF"))
    (RParen ")")))"#
  );
}

#[test]
fn tsql__commands__service_broker__create_queue__schema_qualified__alt__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE QUEUE dbo.ReplyQueue WITH ACTIVATION (STATUS = ON, PROCEDURE_NAME = dbo.proc_handler, MAX_QUEUE_READERS = 2, EXECUTE AS SELF)",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordQueue "QUEUE")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "ReplyQueue"))
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (Identifier "ACTIVATION")
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "STATUS")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (Whitespace " ")
      (KeywordOn "ON"))
    (Comma ",")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "PROCEDURE_NAME")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (DotExpression
        (Whitespace " ")
        (Identifier "dbo")
        (Dot ".")
        (Identifier "proc_handler")))
    (Comma ",")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "MAX_QUEUE_READERS")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "2")))
    (Comma ",")
    (Whitespace " ")
    (KeywordExecute "EXECUTE")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (Identifier "SELF")
    (RParen ")")))"#
  );
}
