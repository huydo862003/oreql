use super::*;

#[test]
fn oracle__select__match_recognize__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM t MATCH_RECOGNIZE (ORDER BY dt MEASURES MATCH_NUMBER() AS mn PATTERN (A B+) DEFINE A AS val > 0, B AS val < 0)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (MatchRecognizeExpression
        (Whitespace " ")
        (Identifier "t")
        (Whitespace " ")
        (KeywordMatchRecognize "MATCH_RECOGNIZE")
        (Whitespace " ")
        (LParen "(")
        (KeywordOrderBy "ORDER BY")
        (Whitespace " ")
        (Identifier "dt")
        (Whitespace " ")
        (Identifier "MEASURES")
        (Whitespace " ")
        (Identifier "MATCH_NUMBER")
        (LParen "(")
        (RParen ")")
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "mn")
        (Whitespace " ")
        (Identifier "PATTERN")
        (Whitespace " ")
        (LParen "(")
        (KeywordA "A")
        (Whitespace " ")
        (Identifier "B")
        (Plus "+")
        (RParen ")")
        (Whitespace " ")
        (Identifier "DEFINE")
        (Whitespace " ")
        (KeywordA "A")
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "val")
        (Whitespace " ")
        (Gt ">")
        (Whitespace " ")
        (Number "0")
        (Comma ",")
        (Whitespace " ")
        (Identifier "B")
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "val")
        (Whitespace " ")
        (Lt "<")
        (Whitespace " ")
        (Number "0")
        (RParen ")")))))"#
  );
}
