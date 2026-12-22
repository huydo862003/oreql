use super::*;

#[test]
fn oracle__select__model_clause__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT country, prod, s FROM sales MODEL DIMENSION BY (country, prod) MEASURES (amount s) RULES (s['US', 'TV'] = 100)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "country")
      (Comma ",")
      (Whitespace " ")
      (Identifier "prod")
      (Comma ",")
      (Whitespace " ")
      (Identifier "s")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "sales")))
  (ModelClause
    (Whitespace " ")
    (KeywordModel "MODEL")
    (Whitespace " ")
    (Identifier "DIMENSION")
    (Whitespace " ")
    (KeywordBy "BY")
    (Whitespace " ")
    (LParen "(")
    (Identifier "country")
    (Comma ",")
    (Whitespace " ")
    (Identifier "prod")
    (RParen ")")
    (Whitespace " ")
    (Identifier "MEASURES")
    (Whitespace " ")
    (LParen "(")
    (Identifier "amount")
    (Whitespace " ")
    (Identifier "s")
    (RParen ")")
    (Whitespace " ")
    (Identifier "RULES")
    (Whitespace " ")
    (LParen "(")
    (Identifier "s")
    (LBracket "[")
    (String "'US'")
    (Comma ",")
    (Whitespace " ")
    (String "'TV'")
    (RBracket "]")
    (Whitespace " ")
    (Eq "=")
    (Whitespace " ")
    (Number "100")
    (RParen ")")))"#
  );
}

#[test]
fn oracle__select__model_partition__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM t MODEL PARTITION BY (a) DIMENSION BY (b) MEASURES (c) RULES (c[1] = 10)",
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
      (Whitespace " ")
      (Identifier "t")))
  (ModelClause
    (Whitespace " ")
    (KeywordModel "MODEL")
    (Whitespace " ")
    (KeywordPartitionBy "PARTITION BY")
    (Whitespace " ")
    (LParen "(")
    (KeywordA "a")
    (RParen ")")
    (Whitespace " ")
    (Identifier "DIMENSION")
    (Whitespace " ")
    (KeywordBy "BY")
    (Whitespace " ")
    (LParen "(")
    (Identifier "b")
    (RParen ")")
    (Whitespace " ")
    (Identifier "MEASURES")
    (Whitespace " ")
    (LParen "(")
    (Identifier "c")
    (RParen ")")
    (Whitespace " ")
    (Identifier "RULES")
    (Whitespace " ")
    (LParen "(")
    (Identifier "c")
    (LBracket "[")
    (Number "1")
    (RBracket "]")
    (Whitespace " ")
    (Eq "=")
    (Whitespace " ")
    (Number "10")
    (RParen ")")))"#
  );
}

#[test]
fn oracle__select__model_measures__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM t MODEL DIMENSION BY (a) MEASURES (b, c) RULES (b[1] = c[1] + 1)",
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
      (Whitespace " ")
      (Identifier "t")))
  (ModelClause
    (Whitespace " ")
    (KeywordModel "MODEL")
    (Whitespace " ")
    (Identifier "DIMENSION")
    (Whitespace " ")
    (KeywordBy "BY")
    (Whitespace " ")
    (LParen "(")
    (KeywordA "a")
    (RParen ")")
    (Whitespace " ")
    (Identifier "MEASURES")
    (Whitespace " ")
    (LParen "(")
    (Identifier "b")
    (Comma ",")
    (Whitespace " ")
    (Identifier "c")
    (RParen ")")
    (Whitespace " ")
    (Identifier "RULES")
    (Whitespace " ")
    (LParen "(")
    (Identifier "b")
    (LBracket "[")
    (Number "1")
    (RBracket "]")
    (Whitespace " ")
    (Eq "=")
    (Whitespace " ")
    (Identifier "c")
    (LBracket "[")
    (Number "1")
    (RBracket "]")
    (Whitespace " ")
    (Plus "+")
    (Whitespace " ")
    (Number "1")
    (RParen ")")))"#
  );
}
