use super::*;

#[test]
fn tsql__commands__create_spatial_index__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE SPATIAL INDEX sidx_geo ON dbo.geo(shape) USING GEOMETRY_GRID WITH (BOUNDING_BOX = (0, 0, 100, 100))",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (IndexTypeModifier
    (Whitespace " ")
    (KeywordSpatial "SPATIAL"))
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "sidx_geo")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "geo"))
  (LParen "(")
  (OrderedExpression
    (Identifier "shape"))
  (RParen ")")
  (Whitespace " ")
  (KeywordUsing "USING")
  (Whitespace " ")
  (Identifier "GEOMETRY_GRID")
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "BOUNDING_BOX")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (TupleExpression
        (Whitespace " ")
        (LParen "(")
        (NumberLiteral
          (Number "0"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "0"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "100"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "100"))
        (RParen ")")))
    (RParen ")")))"#
  );
}
