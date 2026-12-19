use super::*;

#[test]
fn oracle__select__model_clause__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT country, prod, s FROM sales MODEL DIMENSION BY (country, prod) MEASURES (amount s) RULES (s['US', 'TV'] = 100)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "country"))
    (Comma ",")
    (ColumnReference
      (Whitespace " ")
      (Identifier "prod"))
    (Comma ",")
    (ColumnReference
      (Whitespace " ")
      (Identifier "s")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "sales"))))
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
