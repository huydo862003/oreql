use super::*;

/// Oracle SELECT UNIQUE col FROM t (alias for SELECT DISTINCT)
#[test]
fn oracle__select__unique__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT UNIQUE dept, name FROM employees",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SetQuantifier
      (Whitespace " ")
      (KeywordUnique "UNIQUE"))
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "dept")
      (Comma ",")
      (Whitespace " ")
      (Identifier "name")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "employees"))))"#
  );
}

/// Oracle SELECT with PIVOT XML ANY
#[test]
fn oracle__select__pivot_xml_any__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM (SELECT job, sal FROM emp) PIVOT XML (SUM(sal) FOR job IN (ANY))",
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
      (PivotExpression
        (SubqueryExpression
          (Whitespace " ")
          (LParen "(")
          (SelectStatement
            (SelectClause
              (KeywordSelect "SELECT")
              (SelectExpressionList
                (Whitespace " ")
                (Identifier "job")
                (Comma ",")
                (Whitespace " ")
                (Identifier "sal")))
            (FromClause
              (Whitespace " ")
              (KeywordFrom "FROM")
              (TableExpression
                (Whitespace " ")
                (Identifier "emp"))))
          (RParen ")"))
        (PivotClause
          (Whitespace " ")
          (KeywordPivot "PIVOT")
          (CallExpression
            (Whitespace " ")
            (KeywordXml "XML")
            (Whitespace " ")
            (LParen "(")
            (CallExpression
              (Identifier "SUM")
              (LParen "(")
              (Identifier "sal")
              (RParen ")")))
          (Whitespace " ")
          (KeywordFor "FOR")
          (InExpression
            (Whitespace " ")
            (Identifier "job")
            (Whitespace " ")
            (KeywordIn "IN")
            (Whitespace " ")
            (LParen "(")
            (AnyExpression
              (KeywordAny "ANY"))
            (RParen ")"))
          (RParen ")"))))))"#
  );
}

/// Oracle WITH CTE SEARCH BREADTH FIRST
#[test]
fn oracle__select__cte_search_breadth_first__should_parse() {
  assert_tree!(
    OracleDialect,
    "WITH cte(id, pid) AS (SELECT id, pid FROM t UNION ALL SELECT t.id, t.pid FROM t JOIN cte ON t.pid = cte.id) SEARCH BREADTH FIRST BY id SET ord SELECT * FROM cte",
    r#"(SelectStatement
  (WithClause
    (KeywordWith "WITH")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "cte")
      (LParen "(")
      (Identifier "id")
      (Comma ",")
      (Whitespace " ")
      (Identifier "pid")
      (RParen ")")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (LParen "(")
      (UnionExpression
        (SelectStatement
          (SelectClause
            (KeywordSelect "SELECT")
            (SelectExpressionList
              (Whitespace " ")
              (Identifier "id")
              (Comma ",")
              (Whitespace " ")
              (Identifier "pid")))
          (FromClause
            (Whitespace " ")
            (KeywordFrom "FROM")
            (TableExpression
              (Whitespace " ")
              (Identifier "t"))))
        (Whitespace " ")
        (KeywordUnion "UNION")
        (SetQuantifier
          (Whitespace " ")
          (KeywordAll "ALL"))
        (SelectStatement
          (SelectClause
            (Whitespace " ")
            (KeywordSelect "SELECT")
            (SelectExpressionList
              (DotExpression
                (Whitespace " ")
                (Identifier "t")
                (Dot ".")
                (Identifier "id"))
              (Comma ",")
              (DotExpression
                (Whitespace " ")
                (Identifier "t")
                (Dot ".")
                (Identifier "pid"))))
          (FromClause
            (Whitespace " ")
            (KeywordFrom "FROM")
            (JoinExpression
              (TableExpression
                (Whitespace " ")
                (Identifier "t"))
              (Whitespace " ")
              (KeywordJoin "JOIN")
              (TableExpression
                (Whitespace " ")
                (Identifier "cte"))
              (JoinOnClause
                (Whitespace " ")
                (KeywordOn "ON")
                (BinaryExpression
                  (DotExpression
                    (Whitespace " ")
                    (Identifier "t")
                    (Dot ".")
                    (Identifier "pid"))
                  (Operator
                    (Whitespace " ")
                    (Eq "="))
                  (DotExpression
                    (Whitespace " ")
                    (Identifier "cte")
                    (Dot ".")
                    (Identifier "id"))))))))
      (RParen ")")
      (CteSearchClause
        (Whitespace " ")
        (KeywordSearch "SEARCH")
        (Whitespace " ")
        (KeywordBreadth "BREADTH")
        (Whitespace " ")
        (KeywordFirst "FIRST")
        (Whitespace " ")
        (KeywordBy "BY")
        (Whitespace " ")
        (Identifier "id")
        (Whitespace " ")
        (KeywordSet "SET")
        (Whitespace " ")
        (Identifier "ord"))))
  (SelectClause
    (Whitespace " ")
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
      (Identifier "cte"))))"#
  );
}

/// Oracle `SELECT * FROM schema.t@dblink` remote table access via DB link
#[test]
fn oracle__select__dblink__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM schema.t@dblink",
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
      (DbLinkExpression
        (DotExpression
          (Whitespace " ")
          (KeywordSchema "schema")
          (Dot ".")
          (Identifier "t"))
        (At "@")
        (Identifier "dblink")))))"#
  );
}
