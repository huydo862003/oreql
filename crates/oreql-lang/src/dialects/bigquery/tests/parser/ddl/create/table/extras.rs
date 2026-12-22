use super::*;

/// BigQuery `CREATE EXTERNAL TABLE t WITH CONNECTION name OPTIONS (...)`: external table with connection
#[test]
fn bigquery__create_table__with_connection__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "CREATE EXTERNAL TABLE t WITH CONNECTION my_conn OPTIONS (format='CSV', uris=['gs://bucket/file'])",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordExternal "EXTERNAL")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordConnection "CONNECTION")
    (Whitespace " ")
    (Identifier "my_conn"))
  (OptionsProperty
    (Whitespace " ")
    (KeywordOptions "OPTIONS")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (Identifier "format")
        (Operator
          (Eq "="))
        (StringLiteral
          (String "'CSV'")))
      (Comma ",")
      (BinaryExpression
        (Whitespace " ")
        (Identifier "uris")
        (Operator
          (Eq "="))
        (SubscriptExpression
          (LBracket "[")
          (StringLiteral
            (String "'gs://bucket/file'"))
          (RBracket "]")))
      (RParen ")"))))"#
  );
}

/// BigQuery `col ARRAY<FLOAT64> AS ai.embed(...)` AI-generated column
#[test]
fn bigquery__create_table__ai_generated_column__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "CREATE TABLE t (id INT64, embedding ARRAY<FLOAT64> AS ai.embed(model=>'embedding-model', content=>description))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt64 "INT64")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "embedding")
    (DataType
      (Whitespace " ")
      (KeywordArray "ARRAY")
      (Lt "<")
      (DataType
        (KeywordFloat64 "FLOAT64"))
      (Gt ">"))
    (GeneratedExpressionConstraint
      (Whitespace " ")
      (KeywordAs "AS")
      (CallExpression
        (DotExpression
          (Whitespace " ")
          (Identifier "ai")
          (Dot ".")
          (Identifier "embed"))
        (LParen "(")
        (LambdaExpression
          (UnaryExpression
            (Operator
              (KeywordModel "model")))
          (FatArrow "=>")
          (StringLiteral
            (String "'embedding-model'")))
        (Comma ",")
        (LambdaExpression
          (Whitespace " ")
          (Identifier "content")
          (FatArrow "=>")
          (Identifier "description"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}
