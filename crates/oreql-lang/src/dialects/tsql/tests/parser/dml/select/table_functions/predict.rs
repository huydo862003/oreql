use super::*;

#[test]
fn tsql__select__predict__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT d.*, p.Score FROM PREDICT(MODEL = @model, DATA = dbo.t AS d) WITH (Score FLOAT) AS p",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (QualifiedStarExpression
        (Whitespace " ")
        (Identifier "d")
        (Dot ".")
        (Star "*"))
      (Comma ",")
      (DotExpression
        (Whitespace " ")
        (Identifier "p")
        (Dot ".")
        (Identifier "Score"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableAliasExpression
        (TableWithExpression
          (CallExpression
            (Whitespace " ")
            (KeywordPredict "PREDICT")
            (LParen "(")
            (KeywordModel "MODEL")
            (Whitespace " ")
            (Eq "=")
            (PositionalParameter
              (Whitespace " ")
              (Parameter "@model"))
            (Comma ",")
            (Whitespace " ")
            (KeywordData "DATA")
            (Whitespace " ")
            (Eq "=")
            (DotExpression
              (Whitespace " ")
              (Identifier "dbo")
              (Dot ".")
              (Identifier "t"))
            (Whitespace " ")
            (KeywordAs "AS")
            (Whitespace " ")
            (Identifier "d")
            (RParen ")"))
          (WithProperty
            (Whitespace " ")
            (KeywordWith "WITH")
            (Whitespace " ")
            (LParen "(")
            (Identifier "Score")
            (DataType
              (Whitespace " ")
              (KeywordFloat "FLOAT"))
            (RParen ")")))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "p")))))"#
  );
}
