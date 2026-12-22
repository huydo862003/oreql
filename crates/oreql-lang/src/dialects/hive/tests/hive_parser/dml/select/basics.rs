use super::*;

#[test]
fn hive__select__schema_qualified_table__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT id FROM mydb.t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "mydb")
        (Dot ".")
        (Identifier "t")))))"#
  );
}

#[test]
fn hive__select__table_alias_as__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT tbl.id FROM t AS tbl",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (DotExpression
        (Whitespace " ")
        (Identifier "tbl")
        (Dot ".")
        (Identifier "id"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableAliasExpression
        (Whitespace " ")
        (Identifier "t")
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "tbl")))))"#
  );
}

#[test]
fn hive__select__multiple_columns_with_expression__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT id, price * qty AS total FROM orders",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")
      (Comma ",")
      (AliasExpression
        (BinaryExpression
          (Whitespace " ")
          (Identifier "price")
          (Operator
            (Whitespace " ")
            (Star "*"))
          (Whitespace " ")
          (Identifier "qty"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "total"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "orders"))))"#
  );
}

#[test]
fn hive__select__basic__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT id, name FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")
      (Comma ",")
      (Whitespace " ")
      (Identifier "name")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn hive__select__star__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT * FROM t",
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
      (Identifier "t"))))"#
  );
}

#[test]
fn hive__select__from_less__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT 1 + 1",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (BinaryExpression
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))
        (Operator
          (Whitespace " ")
          (Plus "+"))
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}

#[test]
fn hive__select__distinct__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT DISTINCT region FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SetQuantifier
      (Whitespace " ")
      (KeywordDistinct "DISTINCT"))
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "region")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn hive__select__column_alias__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT id AS user_id FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (AliasExpression
        (Whitespace " ")
        (Identifier "id")
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "user_id"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn hive__select__table_alias__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT t.id FROM t t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (DotExpression
        (Whitespace " ")
        (Identifier "t")
        (Dot ".")
        (Identifier "id"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableAliasExpression
        (Whitespace " ")
        (Identifier "t")
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}

#[test]
fn hive__select__transform__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT TRANSFORM(id, name) USING 'myscript.py' AS (out1, out2) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (HiveStreamingSelectList
      (Whitespace " ")
      (KeywordTransform "TRANSFORM")
      (LParen "(")
      (Identifier "id")
      (Comma ",")
      (Whitespace " ")
      (Identifier "name")
      (RParen ")")
      (Whitespace " ")
      (KeywordUsing "USING")
      (StringLiteral
        (Whitespace " ")
        (String "'myscript.py'"))
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (LParen "(")
      (Identifier "out1")
      (Comma ",")
      (Whitespace " ")
      (Identifier "out2")
      (RParen ")")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn hive__select__transform_with_types__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT TRANSFORM(id, name) USING 'myscript.py' AS (out1 STRING, out2 INT) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (HiveStreamingSelectList
      (Whitespace " ")
      (KeywordTransform "TRANSFORM")
      (LParen "(")
      (Identifier "id")
      (Comma ",")
      (Whitespace " ")
      (Identifier "name")
      (RParen ")")
      (Whitespace " ")
      (KeywordUsing "USING")
      (StringLiteral
        (Whitespace " ")
        (String "'myscript.py'"))
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (LParen "(")
      (Identifier "out1")
      (DataType
        (Whitespace " ")
        (KeywordText "STRING"))
      (Comma ",")
      (Whitespace " ")
      (Identifier "out2")
      (DataType
        (Whitespace " ")
        (KeywordInt "INT"))
      (RParen ")")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
