use super::*;

#[test]
fn redshift__select__derived_table__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT a FROM (SELECT a FROM t) sub",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableAliasExpression
        (SubqueryExpression
          (Whitespace " ")
          (LParen "(")
          (SelectStatement
            (SelectClause
              (KeywordSelect "SELECT")
              (SelectExpressionList
                (Whitespace " ")
                (Identifier "a")))
            (FromClause
              (Whitespace " ")
              (KeywordFrom "FROM")
              (TableExpression
                (Whitespace " ")
                (Identifier "t"))))
          (RParen ")"))
        (Whitespace " ")
        (Identifier "sub")))))"#
  );
}

#[test]
fn redshift__select__schema_qualified__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT s.id FROM myschema.t s",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (DotExpression
        (Whitespace " ")
        (Identifier "s")
        (Dot ".")
        (Identifier "id"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableAliasExpression
        (DotExpression
          (Whitespace " ")
          (Identifier "myschema")
          (Dot ".")
          (Identifier "t"))
        (Whitespace " ")
        (Identifier "s")))))"#
  );
}

#[test]
fn redshift__select__multiple_from__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT t1.a, t2.b FROM t1, t2 WHERE t1.id = t2.id",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (DotExpression
        (Whitespace " ")
        (Identifier "t1")
        (Dot ".")
        (Identifier "a"))
      (Comma ",")
      (DotExpression
        (Whitespace " ")
        (Identifier "t2")
        (Dot ".")
        (Identifier "b"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t1"))
    (Comma ",")
    (TableExpression
      (Whitespace " ")
      (Identifier "t2")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "t1")
        (Dot ".")
        (Identifier "id"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (DotExpression
        (Whitespace " ")
        (Identifier "t2")
        (Dot ".")
        (Identifier "id")))))"#
  );
}

#[test]
fn redshift__select__nested_subquery__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT * FROM (SELECT * FROM (SELECT a FROM t) inner_q) outer_q",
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
      (TableAliasExpression
        (SubqueryExpression
          (Whitespace " ")
          (LParen "(")
          (SelectStatement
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
                (TableAliasExpression
                  (SubqueryExpression
                    (Whitespace " ")
                    (LParen "(")
                    (SelectStatement
                      (SelectClause
                        (KeywordSelect "SELECT")
                        (SelectExpressionList
                          (Whitespace " ")
                          (Identifier "a")))
                      (FromClause
                        (Whitespace " ")
                        (KeywordFrom "FROM")
                        (TableExpression
                          (Whitespace " ")
                          (Identifier "t"))))
                    (RParen ")"))
                  (Whitespace " ")
                  (Identifier "inner_q")))))
          (RParen ")"))
        (Whitespace " ")
        (Identifier "outer_q")))))"#
  );
}

#[test]
fn redshift__select__values_derived_table__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT * FROM (VALUES (1, 'a')) AS t(id, name)",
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
      (TableAliasExpression
        (SubqueryExpression
          (Whitespace " ")
          (LParen "(")
          (SelectStatement
            (ValuesClause
              (KeywordValues "VALUES")
              (TupleExpression
                (Whitespace " ")
                (LParen "(")
                (NumberLiteral
                  (Number "1"))
                (Comma ",")
                (StringLiteral
                  (Whitespace " ")
                  (String "'a'"))
                (RParen ")"))))
          (RParen ")"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "t")
        (LParen "(")
        (Identifier "id")
        (Comma ",")
        (Whitespace " ")
        (Identifier "name")
        (RParen ")")))))"#
  );
}
