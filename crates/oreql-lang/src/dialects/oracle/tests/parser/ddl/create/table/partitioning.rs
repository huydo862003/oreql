use super::*;

/// Oracle CREATE TABLE PARTITION BY RANGE - range-based table partitioning
#[test]
fn oracle__create_table__partition_by_range__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (id INT) PARTITION BY RANGE (id) (PARTITION p1 VALUES LESS THAN (100))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (PartitionByProperty
    (Whitespace " ")
    (KeywordPartitionBy "PARTITION BY")
    (Whitespace " ")
    (KeywordRange "RANGE")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "id")
      (RParen ")"))
    (Whitespace " ")
    (LParen "(")
    (KeywordPartition "PARTITION")
    (Whitespace " ")
    (Identifier "p1")
    (Whitespace " ")
    (KeywordValues "VALUES")
    (Whitespace " ")
    (Identifier "LESS")
    (Whitespace " ")
    (Identifier "THAN")
    (Whitespace " ")
    (LParen "(")
    (Number "100")
    (RParen ")")
    (RParen ")")))"#
  );
}

/// Oracle PARTITION BY LIST (col) (PARTITION p0 VALUES ('A', 'B'))
#[test]
fn oracle__create_table__partition_by_list__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (col VARCHAR2(10)) PARTITION BY LIST (col) (PARTITION p0 VALUES ('A', 'B'))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "col")
    (DataType
      (Whitespace " ")
      (KeywordVarchar2 "VARCHAR2")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "10"))
        (RParen ")"))))
  (RParen ")")
  (PartitionByProperty
    (Whitespace " ")
    (KeywordPartitionBy "PARTITION BY")
    (Whitespace " ")
    (KeywordList "LIST")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "col")
      (RParen ")"))
    (Whitespace " ")
    (LParen "(")
    (KeywordPartition "PARTITION")
    (Whitespace " ")
    (Identifier "p0")
    (Whitespace " ")
    (KeywordValues "VALUES")
    (Whitespace " ")
    (LParen "(")
    (String "'A'")
    (Comma ",")
    (Whitespace " ")
    (String "'B'")
    (RParen ")")
    (RParen ")")))"#
  );
}

/// Oracle PARTITION BY RANGE with TABLESPACE inside partition spec
#[test]
fn oracle__create_table__partition_range_tablespace__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (id NUMBER) PARTITION BY RANGE (id) (PARTITION p0 VALUES LESS THAN (100) TABLESPACE ts)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordNumber "NUMBER")))
  (RParen ")")
  (PartitionByProperty
    (Whitespace " ")
    (KeywordPartitionBy "PARTITION BY")
    (Whitespace " ")
    (KeywordRange "RANGE")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "id")
      (RParen ")"))
    (Whitespace " ")
    (LParen "(")
    (KeywordPartition "PARTITION")
    (Whitespace " ")
    (Identifier "p0")
    (Whitespace " ")
    (KeywordValues "VALUES")
    (Whitespace " ")
    (Identifier "LESS")
    (Whitespace " ")
    (Identifier "THAN")
    (Whitespace " ")
    (LParen "(")
    (Number "100")
    (RParen ")")
    (Whitespace " ")
    (KeywordTablespace "TABLESPACE")
    (Whitespace " ")
    (Identifier "ts")
    (RParen ")")))"#
  );
}

/// Oracle PARTITION BY REFERENCE (fk_name)
#[test]
fn oracle__create_table__partition_reference__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (id NUMBER, CONSTRAINT fk FOREIGN KEY (id) REFERENCES parent(id)) PARTITION BY REFERENCE (fk)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordNumber "NUMBER")))
  (Comma ",")
  (ForeignKeyConstraint
    (ConstraintName
      (Whitespace " ")
      (KeywordConstraint "CONSTRAINT")
      (Whitespace " ")
      (Identifier "fk"))
    (Whitespace " ")
    (KeywordForeignKey "FOREIGN KEY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (Identifier "id"))
    (RParen ")")
    (ReferencesConstraint
      (Whitespace " ")
      (KeywordReferences "REFERENCES")
      (Whitespace " ")
      (Identifier "parent")
      (LParen "(")
      (OrderedExpression
        (Identifier "id"))
      (RParen ")")))
  (RParen ")")
  (PartitionByProperty
    (Whitespace " ")
    (KeywordPartitionBy "PARTITION BY")
    (Whitespace " ")
    (Identifier "REFERENCE")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "fk")
      (RParen ")"))))"#
  );
}

/// Oracle PARTITION BY RANGE with multi-partition VALUES LESS THAN
#[test]
fn oracle__create_table__partition_range_values__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (id NUMBER) PARTITION BY RANGE (id) (PARTITION p1 VALUES LESS THAN (100), PARTITION p2 VALUES LESS THAN (MAXVALUE))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordNumber "NUMBER")))
  (RParen ")")
  (PartitionByProperty
    (Whitespace " ")
    (KeywordPartitionBy "PARTITION BY")
    (Whitespace " ")
    (KeywordRange "RANGE")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "id")
      (RParen ")"))
    (Whitespace " ")
    (LParen "(")
    (KeywordPartition "PARTITION")
    (Whitespace " ")
    (Identifier "p1")
    (Whitespace " ")
    (KeywordValues "VALUES")
    (Whitespace " ")
    (Identifier "LESS")
    (Whitespace " ")
    (Identifier "THAN")
    (Whitespace " ")
    (LParen "(")
    (Number "100")
    (RParen ")")
    (Comma ",")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (Whitespace " ")
    (Identifier "p2")
    (Whitespace " ")
    (KeywordValues "VALUES")
    (Whitespace " ")
    (Identifier "LESS")
    (Whitespace " ")
    (Identifier "THAN")
    (Whitespace " ")
    (LParen "(")
    (KeywordMaxvalue "MAXVALUE")
    (RParen ")")
    (RParen ")")))"#
  );
}

/// Oracle PARTITION BY LIST with multi-partition VALUES
#[test]
fn oracle__create_table__partition_list_values__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (id NUMBER) PARTITION BY LIST (region) (PARTITION p1 VALUES ('US'), PARTITION p2 VALUES (DEFAULT))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordNumber "NUMBER")))
  (RParen ")")
  (PartitionByProperty
    (Whitespace " ")
    (KeywordPartitionBy "PARTITION BY")
    (Whitespace " ")
    (KeywordList "LIST")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "region")
      (RParen ")"))
    (Whitespace " ")
    (LParen "(")
    (KeywordPartition "PARTITION")
    (Whitespace " ")
    (Identifier "p1")
    (Whitespace " ")
    (KeywordValues "VALUES")
    (Whitespace " ")
    (LParen "(")
    (String "'US'")
    (RParen ")")
    (Comma ",")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (Whitespace " ")
    (Identifier "p2")
    (Whitespace " ")
    (KeywordValues "VALUES")
    (Whitespace " ")
    (LParen "(")
    (KeywordDefault "DEFAULT")
    (RParen ")")
    (RParen ")")))"#
  );
}

/// Oracle `PARTITION BY HASH (col) (PARTITION p TABLESPACE ts)` hash partitioning
///
/// Parses correctly - PartitionByProperty node is produced
#[test]
fn oracle__create_table__partition_by_hash__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (id NUMBER) PARTITION BY HASH (id) (PARTITION p1 TABLESPACE ts1)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordNumber "NUMBER")))
  (RParen ")")
  (PartitionByProperty
    (Whitespace " ")
    (KeywordPartitionBy "PARTITION BY")
    (Whitespace " ")
    (Identifier "HASH")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "id")
      (RParen ")"))
    (Whitespace " ")
    (LParen "(")
    (KeywordPartition "PARTITION")
    (Whitespace " ")
    (Identifier "p1")
    (Whitespace " ")
    (KeywordTablespace "TABLESPACE")
    (Whitespace " ")
    (Identifier "ts1")
    (RParen ")")))"#
  );
}

/// Oracle `PARTITION BY CONSISTENT HASH (col) PARTITIONS n` Exadata partitioning
#[test]
fn oracle__create_table__partition_consistent_hash__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (id NUMBER) PARTITION BY CONSISTENT HASH (id) PARTITIONS 4",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordNumber "NUMBER")))
  (RParen ")")
  (PartitionByProperty
    (Whitespace " ")
    (KeywordPartitionBy "PARTITION BY")
    (Whitespace " ")
    (Identifier "CONSISTENT")
    (CallExpression
      (Whitespace " ")
      (Identifier "HASH")
      (Whitespace " ")
      (LParen "(")
      (Identifier "id")
      (RParen ")"))
    (Whitespace " ")
    (Identifier "PARTITIONS")
    (Whitespace " ")
    (Number "4")))"#
  );
}

/// Oracle `PARTITION BY DIRECTORY (col)` directory partitioning
///
/// Parses correctly - PartitionByProperty with DIRECTORY as identifier
#[test]
fn oracle__create_table__partition_directory__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (id NUMBER) PARTITION BY DIRECTORY (id)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordNumber "NUMBER")))
  (RParen ")")
  (PartitionByProperty
    (Whitespace " ")
    (KeywordPartitionBy "PARTITION BY")
    (Whitespace " ")
    (Identifier "DIRECTORY")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "id")
      (RParen ")"))))"#
  );
}

/// Oracle `PARTITIONSET BY RANGE (col) PARTITIONS AUTO` sharded partitionset
#[test]
fn oracle__create_table__partitionset_by_range__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (id NUMBER) PARTITIONSET BY RANGE (id) PARTITIONS AUTO",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordNumber "NUMBER")))
  (RParen ")")
  (OraclePartitionsetProperty
    (Whitespace " ")
    (KeywordPartitionset "PARTITIONSET")
    (Whitespace " ")
    (KeywordBy "BY")
    (Whitespace " ")
    (KeywordRange "RANGE")
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (RParen ")")
    (Whitespace " ")
    (Identifier "PARTITIONS")
    (Whitespace " ")
    (Identifier "AUTO")))"#
  );
}

/// Oracle `ORGANIZATION HEAP EXTERNAL PARTITION ATTRIBUTES (...)` external partitioned table
#[test]
fn oracle__create_table__organization_external_partition__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (id NUMBER) ORGANIZATION HEAP EXTERNAL PARTITION ATTRIBUTES (DEFAULT DIRECTORY dir) REJECT LIMIT UNLIMITED",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordNumber "NUMBER")))
  (RParen ")")
  (OracleOrganizationProperty
    (Whitespace " ")
    (KeywordOrganization "ORGANIZATION")
    (Whitespace " ")
    (Identifier "HEAP"))
  (OracleExternalPartitionProperty
    (Whitespace " ")
    (KeywordExternal "EXTERNAL")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (Whitespace " ")
    (Identifier "ATTRIBUTES")
    (Whitespace " ")
    (LParen "(")
    (KeywordDefault "DEFAULT")
    (Whitespace " ")
    (Identifier "DIRECTORY")
    (Whitespace " ")
    (Identifier "dir")
    (RParen ")")
    (Whitespace " ")
    (Identifier "REJECT")
    (Whitespace " ")
    (KeywordLimit "LIMIT")
    (Whitespace " ")
    (Identifier "UNLIMITED")))"#
  );
}
