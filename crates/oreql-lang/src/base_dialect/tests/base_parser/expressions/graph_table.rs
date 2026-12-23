use super::*;

#[test]
fn base__graph_table__node_pattern_and_columns__should_parse() {
  assert_tree!(
    "SELECT GRAPH TABLE (my_graph MATCH (n) COLUMNS (n.id))",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (GraphTableExpression
        (Whitespace " ")
        (KeywordGraph "GRAPH")
        (Whitespace " ")
        (KeywordTable "TABLE")
        (Whitespace " ")
        (LParen "(")
        (Identifier "my_graph")
        (GraphMatchClause
          (Whitespace " ")
          (KeywordMatch "MATCH")
          (GraphPathPattern
            (GraphNodePattern
              (Whitespace " ")
              (LParen "(")
              (Identifier "n")
              (RParen ")"))))
        (GraphColumnsClause
          (Whitespace " ")
          (KeywordColumns "COLUMNS")
          (Whitespace " ")
          (LParen "(")
          (DotExpression
            (Identifier "n")
            (Dot ".")
            (Identifier "id"))
          (RParen ")"))
        (RParen ")")))))"#
  );
}

#[test]
fn base__graph_table__edge_pattern__should_parse() {
  assert_tree!(
    "SELECT GRAPH TABLE (g MATCH (a)-[e]->(b) COLUMNS (a.id, b.name))",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (GraphTableExpression
        (Whitespace " ")
        (KeywordGraph "GRAPH")
        (Whitespace " ")
        (KeywordTable "TABLE")
        (Whitespace " ")
        (LParen "(")
        (Identifier "g")
        (GraphMatchClause
          (Whitespace " ")
          (KeywordMatch "MATCH")
          (GraphPathPattern
            (GraphNodePattern
              (Whitespace " ")
              (LParen "(")
              (Identifier "a")
              (RParen ")"))
            (Minus "-")
            (GraphEdgePattern
              (LBracket "[")
              (Identifier "e")
              (RBracket "]"))
            (Arrow "->")
            (GraphNodePattern
              (LParen "(")
              (Identifier "b")
              (RParen ")"))))
        (GraphColumnsClause
          (Whitespace " ")
          (KeywordColumns "COLUMNS")
          (Whitespace " ")
          (LParen "(")
          (DotExpression
            (Identifier "a")
            (Dot ".")
            (Identifier "id"))
          (Comma ",")
          (DotExpression
            (Whitespace " ")
            (Identifier "b")
            (Dot ".")
            (Identifier "name"))
          (RParen ")"))
        (RParen ")")))))"#
  );
}

#[test]
fn base__graph_table__with_where__should_parse() {
  assert_tree!(
    "SELECT GRAPH TABLE (g MATCH (n) WHERE n.age > 18 COLUMNS (n.id))",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (GraphTableExpression
        (Whitespace " ")
        (KeywordGraph "GRAPH")
        (Whitespace " ")
        (KeywordTable "TABLE")
        (Whitespace " ")
        (LParen "(")
        (Identifier "g")
        (GraphMatchClause
          (Whitespace " ")
          (KeywordMatch "MATCH")
          (GraphPathPattern
            (GraphNodePattern
              (Whitespace " ")
              (LParen "(")
              (Identifier "n")
              (RParen ")"))))
        (Whitespace " ")
        (KeywordWhere "WHERE")
        (BinaryExpression
          (DotExpression
            (Whitespace " ")
            (Identifier "n")
            (Dot ".")
            (Identifier "age"))
          (Operator
            (Whitespace " ")
            (Gt ">"))
          (NumberLiteral
            (Whitespace " ")
            (Number "18")))
        (GraphColumnsClause
          (Whitespace " ")
          (KeywordColumns "COLUMNS")
          (Whitespace " ")
          (LParen "(")
          (DotExpression
            (Identifier "n")
            (Dot ".")
            (Identifier "id"))
          (RParen ")"))
        (RParen ")")))))"#
  );
}

/// GRAPH TABLE in FROM clause with IS label filter - SQL:2023 PGQ canonical usage
#[test]
fn base__graph_table__in_from__label_filter__should_parse() {
  assert_tree!(
    "SELECT sender FROM GRAPH TABLE (g MATCH (n IS customer) COLUMNS (n.name AS sender))",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "sender")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (GraphTableExpression
        (Whitespace " ")
        (KeywordGraph "GRAPH")
        (Whitespace " ")
        (KeywordTable "TABLE")
        (Whitespace " ")
        (LParen "(")
        (Identifier "g")
        (GraphMatchClause
          (Whitespace " ")
          (KeywordMatch "MATCH")
          (GraphPathPattern
            (GraphNodePattern
              (Whitespace " ")
              (LParen "(")
              (Identifier "n")
              (GraphLabelFilter
                (Whitespace " ")
                (KeywordIs "IS")
                (Whitespace " ")
                (Identifier "customer"))
              (RParen ")"))))
        (GraphColumnsClause
          (Whitespace " ")
          (KeywordColumns "COLUMNS")
          (Whitespace " ")
          (LParen "(")
          (DotExpression
            (Identifier "n")
            (Dot ".")
            (Identifier "name"))
          (Whitespace " ")
          (KeywordAs "AS")
          (Whitespace " ")
          (Identifier "sender")
          (RParen ")"))
        (RParen ")")))))"#
  );
}

/// Full PGQ query: multi-hop path with IS label filters, colon-label edge, quantifier, WHERE, COLUMNS alias
#[test]
fn base__graph_table__full_pgq__label_colon_quantifier_where__should_parse() {
  assert_tree!(
    "SELECT sender, receiver FROM GRAPH TABLE (financial_graph MATCH (c1 IS customer)-[:owns]->(a1 IS account) -[t IS transfers]->{1,3}(a2 IS account) <-[:owns]-(c2 IS customer) WHERE c1.city = 'Hanoi' COLUMNS (c1.name AS sender, c2.name AS receiver, COUNT(t.amount) AS hops))",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "sender")
      (Comma ",")
      (Whitespace " ")
      (Identifier "receiver")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (GraphTableExpression
        (Whitespace " ")
        (KeywordGraph "GRAPH")
        (Whitespace " ")
        (KeywordTable "TABLE")
        (Whitespace " ")
        (LParen "(")
        (Identifier "financial_graph")
        (GraphMatchClause
          (Whitespace " ")
          (KeywordMatch "MATCH")
          (GraphPathPattern
            (GraphNodePattern
              (Whitespace " ")
              (LParen "(")
              (Identifier "c1")
              (GraphLabelFilter
                (Whitespace " ")
                (KeywordIs "IS")
                (Whitespace " ")
                (Identifier "customer"))
              (RParen ")"))
            (Minus "-")
            (GraphEdgePattern
              (LBracket "[")
              (GraphLabelFilter
                (Colon ":")
                (Identifier "owns"))
              (RBracket "]"))
            (Arrow "->")
            (GraphNodePattern
              (LParen "(")
              (Identifier "a1")
              (GraphLabelFilter
                (Whitespace " ")
                (KeywordIs "IS")
                (Whitespace " ")
                (Identifier "account"))
              (RParen ")"))
            (Whitespace " ")
            (Minus "-")
            (GraphEdgePattern
              (LBracket "[")
              (Identifier "t")
              (GraphLabelFilter
                (Whitespace " ")
                (KeywordIs "IS")
                (Whitespace " ")
                (Identifier "transfers"))
              (RBracket "]"))
            (Arrow "->")
            (GraphPathQuantifier
              (LBrace "{")
              (Number "1")
              (Comma ",")
              (Number "3")
              (RBrace "}"))
            (GraphNodePattern
              (LParen "(")
              (Identifier "a2")
              (GraphLabelFilter
                (Whitespace " ")
                (KeywordIs "IS")
                (Whitespace " ")
                (Identifier "account"))
              (RParen ")"))
            (Whitespace " ")
            (Lt "<")
            (Minus "-")
            (GraphEdgePattern
              (LBracket "[")
              (GraphLabelFilter
                (Colon ":")
                (Identifier "owns"))
              (RBracket "]"))
            (Minus "-")
            (GraphNodePattern
              (LParen "(")
              (Identifier "c2")
              (GraphLabelFilter
                (Whitespace " ")
                (KeywordIs "IS")
                (Whitespace " ")
                (Identifier "customer"))
              (RParen ")"))))
        (Whitespace " ")
        (KeywordWhere "WHERE")
        (BinaryExpression
          (DotExpression
            (Whitespace " ")
            (Identifier "c1")
            (Dot ".")
            (Identifier "city"))
          (Operator
            (Whitespace " ")
            (Eq "="))
          (StringLiteral
            (Whitespace " ")
            (String "'Hanoi'")))
        (GraphColumnsClause
          (Whitespace " ")
          (KeywordColumns "COLUMNS")
          (Whitespace " ")
          (LParen "(")
          (DotExpression
            (Identifier "c1")
            (Dot ".")
            (Identifier "name"))
          (Whitespace " ")
          (KeywordAs "AS")
          (Whitespace " ")
          (Identifier "sender")
          (Comma ",")
          (DotExpression
            (Whitespace " ")
            (Identifier "c2")
            (Dot ".")
            (Identifier "name"))
          (Whitespace " ")
          (KeywordAs "AS")
          (Whitespace " ")
          (Identifier "receiver")
          (Comma ",")
          (CallExpression
            (Whitespace " ")
            (Identifier "COUNT")
            (LParen "(")
            (DotExpression
              (Identifier "t")
              (Dot ".")
              (Identifier "amount"))
            (RParen ")"))
          (Whitespace " ")
          (KeywordAs "AS")
          (Whitespace " ")
          (Identifier "hops")
          (RParen ")"))
        (RParen ")")))))"#
  );
}
