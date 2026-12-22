use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::OracleDialect;

/// [Dispatch handler] Parse Oracle `CREATE INDEX ... TABLESPACE name` or `PARALLEL [n]`
#[inline]
pub fn parse_oracle_index_tablespace_or_parallel(context: &mut ParserContext<'_>) {
  let kind = context.next_significant_kind::<OracleDialect>();
  context.eat_next_significant_token::<OracleDialect>(); // TABLESPACE or PARALLEL
  if kind == OreqlSyntaxKind::KeywordTablespace {
    OracleDialect::parse_identifier(context);
  } else if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::Number) {
    OracleDialect::parse_expression(context);
  }
}

/// [Dispatch handler] Parse Oracle `PARTITION BY RANGE (id) (PARTITION p1 VALUES LESS THAN (100))`
#[inline]
pub fn parse_oracle_partition_by_property(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // PARTITION BY
  if matches!(
    context.next_significant_kind::<OracleDialect>(),
    OreqlSyntaxKind::KeywordRange | OreqlSyntaxKind::KeywordList | OreqlSyntaxKind::Identifier
  ) {
    context.eat_next_significant_token::<OracleDialect>();
  }
  if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::LParen) {
    OracleDialect::parse_atom(context);
  } else {
    OracleDialect::parse_expression(context);
  }
  if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::LParen) {
    let after_lparen = context.get_token_index_of_nth_significant::<OracleDialect>(1);
    if context.peek_nth_token::<OracleDialect>(after_lparen).kind
      == OreqlSyntaxKind::KeywordPartition
    {
      context.eat_next_significant_token::<OracleDialect>(); // (
      let mut depth = 1usize;
      while depth > 0 && context.next_significant_kind::<OracleDialect>() != OreqlSyntaxKind::Eof {
        let next_kind = context.next_significant_kind::<OracleDialect>();
        if next_kind == OreqlSyntaxKind::LParen {
          depth += 1;
        } else if next_kind == OreqlSyntaxKind::RParen {
          depth -= 1;
        }
        context.eat_next_significant_token::<OracleDialect>();
      }
    }
  }
  // Optional PARTITIONS n (e.g. CONSISTENT HASH (col) PARTITIONS 4)
  if context.next_significant_kind::<OracleDialect>() == OreqlSyntaxKind::Identifier {
    let is_partitions = {
      let tok = context.peek_next_significant_token::<OracleDialect>();
      let s = tok.string.start_byte_offset as usize;
      let e = tok.string.end_byte_offset as usize;
      context
        .source_bytes()
        .get(s..e)
        .map(|b| b.eq_ignore_ascii_case(b"PARTITIONS"))
        .unwrap_or(false)
    };
    if is_partitions {
      context.eat_next_significant_token::<OracleDialect>(); // PARTITIONS
      if matches!(
        context.next_significant_kind::<OracleDialect>(),
        OreqlSyntaxKind::Number | OreqlSyntaxKind::Identifier
      ) {
        context.eat_next_significant_token::<OracleDialect>(); // n or AUTO
      }
    }
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::PartitionByProperty);
}

/// [Dispatch handler] Parse Oracle `COMPRESS` or `NOCOMPRESS` table/index storage clause
#[inline]
pub fn parse_oracle_compress_property(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // COMPRESS
  context
    .builder
    .finish_node(OreqlSyntaxKind::CompressProperty);
}

/// [Dispatch handler] Parse Oracle `NOCOMPRESS` table/index storage clause
#[inline]
pub fn parse_oracle_nocompress_property(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // NOCOMPRESS
  context
    .builder
    .finish_node(OreqlSyntaxKind::NocompressProperty);
}

/// [Dispatch handler] Parse Oracle `INMEMORY [MEMCOMPRESS FOR {QUERY|DML|...}] [PRIORITY {NONE|LOW|MEDIUM|HIGH|CRITICAL}]` table property
#[inline]
pub fn parse_oracle_inmemory_property(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // INMEMORY
  // Optional MEMCOMPRESS FOR level
  if context.next_significant_kind::<OracleDialect>() == OreqlSyntaxKind::Identifier {
    let is_memcompress = {
      let (s, e) = {
        let tok = context.peek_next_significant_token::<OracleDialect>();
        (
          tok.string.start_byte_offset as usize,
          tok.string.end_byte_offset as usize,
        )
      };
      context
        .source_bytes()
        .get(s..e)
        .map(|b| b.eq_ignore_ascii_case(b"MEMCOMPRESS"))
        .unwrap_or(false)
    };
    if is_memcompress {
      context.eat_next_significant_token::<OracleDialect>(); // MEMCOMPRESS
      if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::KeywordFor) {
        context.eat_next_significant_token::<OracleDialect>(); // FOR
        // compression level: QUERY, DML, CAPACITY, NO MEMCOMPRESS (identifier or keyword)
        if matches!(
          context.next_significant_kind::<OracleDialect>(),
          OreqlSyntaxKind::KeywordQuery | OreqlSyntaxKind::Identifier
        ) {
          context.eat_next_significant_token::<OracleDialect>();
        }
      }
    }
  }
  // Optional PRIORITY {NONE|LOW|MEDIUM|HIGH|CRITICAL}
  if context.next_significant_kind::<OracleDialect>() == OreqlSyntaxKind::Identifier {
    let is_priority = {
      let (s, e) = {
        let tok = context.peek_next_significant_token::<OracleDialect>();
        (
          tok.string.start_byte_offset as usize,
          tok.string.end_byte_offset as usize,
        )
      };
      context
        .source_bytes()
        .get(s..e)
        .map(|b| b.eq_ignore_ascii_case(b"PRIORITY"))
        .unwrap_or(false)
    };
    if is_priority {
      context.eat_next_significant_token::<OracleDialect>(); // PRIORITY
      if context.next_significant_kind::<OracleDialect>() == OreqlSyntaxKind::Identifier {
        context.eat_next_significant_token::<OracleDialect>(); // NONE|LOW|MEDIUM|HIGH|CRITICAL
      }
    }
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::OracleInmemoryProperty);
}

/// [Dispatch handler] Parse Oracle `ORGANIZATION {INDEX|EXTERNAL (...)|HEAP}` table property
#[inline]
pub fn parse_oracle_organization_property(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // ORGANIZATION
  let is_external =
    context.next_significant_kind::<OracleDialect>() == OreqlSyntaxKind::KeywordExternal;
  // eat INDEX, EXTERNAL, HEAP, or other identifier
  if matches!(
    context.next_significant_kind::<OracleDialect>(),
    OreqlSyntaxKind::KeywordIndex | OreqlSyntaxKind::KeywordExternal | OreqlSyntaxKind::Identifier
  ) {
    context.eat_next_significant_token::<OracleDialect>();
  }
  if is_external {
    // Consume the parenthesized EXTERNAL clause, tracking nested parens
    if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::LParen) {
      context.eat_next_significant_token::<OracleDialect>(); // (
      let mut depth: usize = 1;
      loop {
        match context.next_significant_kind::<OracleDialect>() {
          OreqlSyntaxKind::Eof => break,
          OreqlSyntaxKind::LParen => {
            depth += 1;
            context.eat_next_significant_token::<OracleDialect>();
          }
          OreqlSyntaxKind::RParen => {
            depth -= 1;
            context.eat_next_significant_token::<OracleDialect>();
            if depth == 0 {
              break;
            }
          }
          _ => {
            context.eat_next_significant_token::<OracleDialect>();
          }
        }
      }
    }
  } else {
    // INDEX-organized: optional OVERFLOW [TABLESPACE name]
    if context.next_significant_kind::<OracleDialect>() == OreqlSyntaxKind::Identifier {
      let is_overflow = {
        let (s, e) = {
          let tok = context.peek_next_significant_token::<OracleDialect>();
          (
            tok.string.start_byte_offset as usize,
            tok.string.end_byte_offset as usize,
          )
        };
        context
          .source_bytes()
          .get(s..e)
          .map(|b| b.eq_ignore_ascii_case(b"OVERFLOW"))
          .unwrap_or(false)
      };
      if is_overflow {
        context.eat_next_significant_token::<OracleDialect>(); // OVERFLOW
        if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::KeywordTablespace) {
          context.eat_next_significant_token::<OracleDialect>(); // TABLESPACE
          OracleDialect::parse_identifier(context);
        }
      }
    }
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::OracleOrganizationProperty);
}

/// [Dispatch handler] Parse Oracle `LOGGING` table/index storage property
#[inline]
pub fn parse_oracle_logging_property(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // LOGGING
  context
    .builder
    .finish_node(OreqlSyntaxKind::OracleLoggingProperty);
}

/// [Dispatch handler] Parse Oracle `NOLOGGING` table/index storage property
#[inline]
pub fn parse_oracle_nologging_property(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // NOLOGGING
  context
    .builder
    .finish_node(OreqlSyntaxKind::OracleNologgingProperty);
}

/// [Dispatch handler] Parse Oracle `ROW ARCHIVAL` ILM row-level archival table property
#[inline]
pub fn parse_oracle_row_archival_property(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // ROW
  context.eat_next_significant_token::<OracleDialect>(); // ARCHIVAL
  context
    .builder
    .finish_node(OreqlSyntaxKind::OracleRowArchivalProperty);
}

/// [Dispatch handler] Parse Oracle `MEMOPTIMIZE FOR {READ|WRITE}` MemOptimized Rowstore property
#[inline]
pub fn parse_oracle_memoptimize_property(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // MEMOPTIMIZE
  if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::KeywordFor) {
    context.eat_next_significant_token::<OracleDialect>(); // FOR
    // READ or WRITE - READ is now a keyword in Oracle tokenizer
    if matches!(
      context.next_significant_kind::<OracleDialect>(),
      OreqlSyntaxKind::Identifier | OreqlSyntaxKind::KeywordRead
    ) {
      context.eat_next_significant_token::<OracleDialect>();
    }
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::OracleMemoptimizeProperty);
}

/// [Dispatch handler] Parse Oracle `SHARING = {METADATA|DATA|EXTENDED DATA|NONE}` application container sharing
#[inline]
pub fn parse_oracle_sharing_property(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // SHARING
  if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::Eq) {
    context.eat_next_significant_token::<OracleDialect>(); // =
    // METADATA, DATA, EXTENDED DATA, NONE: identifiers in Oracle tokenizer
    if matches!(
      context.next_significant_kind::<OracleDialect>(),
      OreqlSyntaxKind::Identifier | OreqlSyntaxKind::KeywordData
    ) {
      context.eat_next_significant_token::<OracleDialect>(); // first word (METADATA, EXTENDED, NONE, DATA)
      // EXTENDED DATA is two words: eat the second
      if context.next_significant_kind::<OracleDialect>() == OreqlSyntaxKind::KeywordData {
        context.eat_next_significant_token::<OracleDialect>();
      }
    }
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::OracleSharingProperty);
}

/// [Dispatch handler] Parse Oracle `LOGICAL REPLICATION [ALLOW_NOVALIDATE_FK] ENABLED|DISABLED`
#[inline]
pub fn parse_oracle_logical_replication_property(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // LOGICAL
  if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::KeywordReplication) {
    context.eat_next_significant_token::<OracleDialect>(); // REPLICATION
  }
  // Optional ALLOW_NOVALIDATE_FK identifier
  if context.next_significant_kind::<OracleDialect>() == OreqlSyntaxKind::Identifier {
    let is_allow = {
      let tok = context.peek_next_significant_token::<OracleDialect>();
      let s = tok.string.start_byte_offset as usize;
      let e = tok.string.end_byte_offset as usize;
      context
        .source_bytes()
        .get(s..e)
        .map(|b| b.eq_ignore_ascii_case(b"ALLOW_NOVALIDATE_FK"))
        .unwrap_or(false)
    };
    if is_allow {
      context.eat_next_significant_token::<OracleDialect>(); // ALLOW_NOVALIDATE_FK
    }
  }
  // ENABLED or DISABLED (Identifier in Oracle tokenizer for DISABLED; KeywordEnabled for ENABLED)
  if matches!(
    context.next_significant_kind::<OracleDialect>(),
    OreqlSyntaxKind::KeywordEnabled | OreqlSyntaxKind::Identifier
  ) {
    context.eat_next_significant_token::<OracleDialect>();
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::OracleLogicalReplicationProperty);
}

/// [Dispatch handler] Parse Oracle `FLASHBACK ARCHIVE [archive_name]` table property
#[inline]
pub fn parse_oracle_flashback_archive_property(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // FLASHBACK
  if context.next_significant_kind::<OracleDialect>() == OreqlSyntaxKind::Identifier {
    let is_archive = {
      let tok = context.peek_next_significant_token::<OracleDialect>();
      let s = tok.string.start_byte_offset as usize;
      let e = tok.string.end_byte_offset as usize;
      context
        .source_bytes()
        .get(s..e)
        .map(|b| b.eq_ignore_ascii_case(b"ARCHIVE"))
        .unwrap_or(false)
    };
    if is_archive {
      context.eat_next_significant_token::<OracleDialect>(); // ARCHIVE
      // Optional archive name identifier
      if context.next_significant_kind::<OracleDialect>() == OreqlSyntaxKind::Identifier {
        context.eat_next_significant_token::<OracleDialect>(); // archive_name
      }
    }
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::OracleFlashbackArchiveProperty);
}

/// [Dispatch handler] Parse Oracle `NESTED TABLE col STORE AS nt_name` table storage property
#[inline]
pub fn parse_oracle_nested_table_property(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // NESTED
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordTable);
  // column name (identifier)
  if context.next_significant_kind::<OracleDialect>() == OreqlSyntaxKind::Identifier {
    context.eat_next_significant_token::<OracleDialect>(); // col_name
  }
  // STORE AS nt_name
  let is_store = {
    let tok = context.peek_next_significant_token::<OracleDialect>();
    let s = tok.string.start_byte_offset as usize;
    let e = tok.string.end_byte_offset as usize;
    context
      .source_bytes()
      .get(s..e)
      .map(|b| b.eq_ignore_ascii_case(b"STORE"))
      .unwrap_or(false)
  };
  if is_store {
    context.eat_next_significant_token::<OracleDialect>(); // STORE
    context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordAs);
    if context.next_significant_kind::<OracleDialect>() == OreqlSyntaxKind::Identifier {
      context.eat_next_significant_token::<OracleDialect>(); // nt_name
    }
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::OracleNestedTableProperty);
}

/// [Dispatch handler] Parse Oracle blockchain table retention options
/// `NO DROP UNTIL n DAYS IDLE NO DELETE UNTIL n DAYS AFTER INSERT HASH ALGORITHM alg VERSION v`
#[inline]
pub fn parse_oracle_blockchain_table_options(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  // Eat all remaining blockchain retention / hash / version tokens greedily
  loop {
    match context.next_significant_kind::<OracleDialect>() {
      OreqlSyntaxKind::KeywordNo
      | OreqlSyntaxKind::KeywordDrop
      | OreqlSyntaxKind::KeywordDelete
      | OreqlSyntaxKind::KeywordUntil
      | OreqlSyntaxKind::KeywordAfter
      | OreqlSyntaxKind::KeywordInsert
      | OreqlSyntaxKind::Number
      | OreqlSyntaxKind::Identifier => {
        context.eat_next_significant_token::<OracleDialect>();
      }
      _ => break,
    }
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::OracleBlockchainTableModifier);
}

/// [Dispatch handler] Parse Oracle `ATTRIBUTE CLUSTERING BY (cols)` table property
#[inline]
pub fn parse_oracle_attribute_clustering_property(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // ATTRIBUTE
  if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::KeywordClustering) {
    context.eat_next_significant_token::<OracleDialect>(); // CLUSTERING
  }
  if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::KeywordBy) {
    context.eat_next_significant_token::<OracleDialect>(); // BY
  }
  if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::LParen) {
    OracleDialect::parse_atom(context); // (col_list)
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::OracleAttributeClusteringProperty);
}

/// [Dispatch handler] Parse Oracle `ILM ADD POLICY ... SEGMENT|ROW AFTER n DAYS|MONTHS OF NO ACCESS|MODIFICATION`
/// Also handles `ILM ADD POLICY TIER TO tablespace SEGMENT AFTER n MONTHS OF NO ACCESS`
#[inline]
pub fn parse_oracle_ilm_property(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // ILM
  // Eat all ILM policy tokens greedily until statement boundary
  loop {
    match context.next_significant_kind::<OracleDialect>() {
      OreqlSyntaxKind::KeywordAdd
      | OreqlSyntaxKind::KeywordRow
      | OreqlSyntaxKind::KeywordCompress
      | OreqlSyntaxKind::KeywordNo
      | OreqlSyntaxKind::KeywordOf
      | OreqlSyntaxKind::KeywordAfter
      | OreqlSyntaxKind::KeywordTo
      | OreqlSyntaxKind::KeywordAccess
      | OreqlSyntaxKind::Number
      | OreqlSyntaxKind::Identifier => {
        context.eat_next_significant_token::<OracleDialect>();
      }
      _ => break,
    }
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::OracleIlmProperty);
}

/// [Dispatch handler] Parse Oracle `ANNOTATIONS (name [= 'val'] [, ...])` column/index annotation
#[inline]
pub fn parse_oracle_annotations(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // ANNOTATIONS
  if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::LParen) {
    // Eat everything inside the parens
    context.eat_next_significant_token::<OracleDialect>(); // (
    let mut depth = 1usize;
    loop {
      match context.next_significant_kind::<OracleDialect>() {
        OreqlSyntaxKind::Eof => break,
        OreqlSyntaxKind::LParen => {
          depth += 1;
          context.eat_next_significant_token::<OracleDialect>();
        }
        OreqlSyntaxKind::RParen => {
          depth -= 1;
          context.eat_next_significant_token::<OracleDialect>(); // )
          if depth == 0 {
            break;
          }
        }
        _ => {
          context.eat_next_significant_token::<OracleDialect>();
        }
      }
    }
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::OracleAnnotationsClause);
}

/// [Dispatch handler] Parse Oracle `INDEXTYPE IS schema.type` domain index type clause
#[inline]
pub fn parse_oracle_indextype(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // INDEXTYPE
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordIs);
  OracleDialect::parse_name_reference(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::OracleIndextypeClause);
}

/// [Dispatch handler] Parse Oracle `OBJECT IDENTIFIER IS PRIMARY KEY` or `OBJECT IDENTIFIER IS SYSTEM GENERATED`
/// after an OF type clause in an object table definition
#[inline]
pub fn parse_oracle_object_identifier_clause(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // OBJECT
  // eat IDENTIFIER (it's an Identifier token since we didn't register it as keyword)
  if context.next_significant_kind::<OracleDialect>() == OreqlSyntaxKind::Identifier {
    context.eat_next_significant_token::<OracleDialect>(); // IDENTIFIER
  }
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordIs);
  // PRIMARY KEY or SYSTEM GENERATED
  match context.next_significant_kind::<OracleDialect>() {
    OreqlSyntaxKind::KeywordPrimaryKey => {
      context.eat_next_significant_token::<OracleDialect>(); // PRIMARY KEY
    }
    OreqlSyntaxKind::Identifier => {
      context.eat_next_significant_token::<OracleDialect>(); // SYSTEM
      if context.next_significant_kind::<OracleDialect>() == OreqlSyntaxKind::Identifier {
        context.eat_next_significant_token::<OracleDialect>(); // GENERATED
      }
    }
    _ => {}
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::OracleObjectIdentifierClause);
}

/// [Dispatch handler] Parse Oracle `XMLTYPE col STORE AS CLOB|BINARY XML|OBJECT RELATIONAL` XMLType storage clause
#[inline]
pub fn parse_oracle_xmltype_storage_property(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // XMLTYPE
  // col_name (identifier)
  if context.next_significant_kind::<OracleDialect>() == OreqlSyntaxKind::Identifier {
    context.eat_next_significant_token::<OracleDialect>(); // col_name
  }
  // STORE (identifier check)
  let is_store = {
    let tok = context.peek_next_significant_token::<OracleDialect>();
    let s = tok.string.start_byte_offset as usize;
    let e = tok.string.end_byte_offset as usize;
    context
      .source_bytes()
      .get(s..e)
      .map(|b| b.eq_ignore_ascii_case(b"STORE"))
      .unwrap_or(false)
  };
  if context.next_significant_kind::<OracleDialect>() == OreqlSyntaxKind::Identifier && is_store {
    context.eat_next_significant_token::<OracleDialect>(); // STORE
    context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordAs);
    // storage type: CLOB, BINARY (XML), OBJECT (RELATIONAL): keyword or identifier
    match context.next_significant_kind::<OracleDialect>() {
      OreqlSyntaxKind::KeywordClob
      | OreqlSyntaxKind::KeywordBinary
      | OreqlSyntaxKind::KeywordObject
      | OreqlSyntaxKind::Identifier => {
        context.eat_next_significant_token::<OracleDialect>(); // main storage keyword
        // BINARY XML or OBJECT RELATIONAL: second word
        if context.next_significant_kind::<OracleDialect>() == OreqlSyntaxKind::Identifier {
          context.eat_next_significant_token::<OracleDialect>();
        }
      }
      _ => {}
    }
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::OracleXmltypeStorageProperty);
}

/// [Dispatch handler] Parse Oracle `EXTERNAL PARTITION ATTRIBUTES (DEFAULT DIRECTORY dir) REJECT LIMIT UNLIMITED`
/// external partitioned table attribute clause after ORGANIZATION HEAP
#[inline]
pub fn parse_oracle_external_partition_property(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // EXTERNAL
  // eat PARTITION (keyword)
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordPartition);
  // eat ATTRIBUTES (identifier)
  if context.next_significant_kind::<OracleDialect>() == OreqlSyntaxKind::Identifier {
    context.eat_next_significant_token::<OracleDialect>(); // ATTRIBUTES
  }
  // consume the parenthesized clause
  if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::LParen) {
    context.eat_next_significant_token::<OracleDialect>(); // (
    let mut depth: usize = 1;
    loop {
      match context.next_significant_kind::<OracleDialect>() {
        OreqlSyntaxKind::Eof => break,
        OreqlSyntaxKind::LParen => {
          depth += 1;
          context.eat_next_significant_token::<OracleDialect>();
        }
        OreqlSyntaxKind::RParen => {
          depth -= 1;
          context.eat_next_significant_token::<OracleDialect>();
          if depth == 0 {
            break;
          }
        }
        _ => {
          context.eat_next_significant_token::<OracleDialect>();
        }
      }
    }
  }
  // REJECT LIMIT UNLIMITED: eat greedily
  loop {
    match context.next_significant_kind::<OracleDialect>() {
      OreqlSyntaxKind::KeywordLimit | OreqlSyntaxKind::Identifier => {
        context.eat_next_significant_token::<OracleDialect>();
      }
      _ => break,
    }
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::OracleExternalPartitionProperty);
}

/// [Dispatch handler] Parse Oracle `PARTITIONSET BY RANGE (col) PARTITIONS AUTO` sharded table
#[inline]
pub fn parse_oracle_partitionset_property(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // PARTITIONSET
  // Eat all partitionset tokens greedily until statement boundary
  loop {
    match context.next_significant_kind::<OracleDialect>() {
      OreqlSyntaxKind::KeywordBy
      | OreqlSyntaxKind::KeywordRange
      | OreqlSyntaxKind::LParen
      | OreqlSyntaxKind::RParen
      | OreqlSyntaxKind::Identifier => {
        context.eat_next_significant_token::<OracleDialect>();
      }
      _ => break,
    }
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::OraclePartitionsetProperty);
}
