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

#[test]
fn oracle__select__match_recognize_measures__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM t MATCH_RECOGNIZE (PARTITION BY a ORDER BY b MEASURES FIRST(c) AS first_c PATTERN (A B) DEFINE A AS a > 0, B AS b > 0)",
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
        (KeywordPartitionBy "PARTITION BY")
        (Whitespace " ")
        (KeywordA "a")
        (Whitespace " ")
        (KeywordOrderBy "ORDER BY")
        (Whitespace " ")
        (Identifier "b")
        (Whitespace " ")
        (Identifier "MEASURES")
        (Whitespace " ")
        (KeywordFirst "FIRST")
        (LParen "(")
        (Identifier "c")
        (RParen ")")
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "first_c")
        (Whitespace " ")
        (Identifier "PATTERN")
        (Whitespace " ")
        (LParen "(")
        (KeywordA "A")
        (Whitespace " ")
        (Identifier "B")
        (RParen ")")
        (Whitespace " ")
        (Identifier "DEFINE")
        (Whitespace " ")
        (KeywordA "A")
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (KeywordA "a")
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
        (Identifier "b")
        (Whitespace " ")
        (Gt ">")
        (Whitespace " ")
        (Number "0")
        (RParen ")")))))"#
  );
}

#[test]
fn oracle__select__match_recognize_one_row__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM t MATCH_RECOGNIZE (ORDER BY a ONE ROW PER MATCH PATTERN (X+) DEFINE X AS a > 0)",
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
        (KeywordA "a")
        (Whitespace " ")
        (Identifier "ONE")
        (Whitespace " ")
        (KeywordRow "ROW")
        (Whitespace " ")
        (Identifier "PER")
        (Whitespace " ")
        (KeywordMatch "MATCH")
        (Whitespace " ")
        (Identifier "PATTERN")
        (Whitespace " ")
        (LParen "(")
        (Identifier "X")
        (Plus "+")
        (RParen ")")
        (Whitespace " ")
        (Identifier "DEFINE")
        (Whitespace " ")
        (Identifier "X")
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (KeywordA "a")
        (Whitespace " ")
        (Gt ">")
        (Whitespace " ")
        (Number "0")
        (RParen ")")))))"#
  );
}
