use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::HiveDialect;

/// Parse `LOAD DATA [LOCAL] INPATH 'path' [OVERWRITE] INTO TABLE tbl [PARTITION (...)]`
pub fn parse_load_data_statement(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordLoad));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // LOAD
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordData);
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordLocal);
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordInpath);
  HiveDialect::parse_expression(context); // path
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordOverwrite);
  if context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordInto) {
    context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordTable);
    HiveDialect::parse_name_reference(context);
  }
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordPartition) {
    super::super::parse_partition_spec(context);
  }
  context.builder.finish_node(OreqlSyntaxKind::LoadStatement);
}

/// Parse `INSERT OVERWRITE DIRECTORY '/path' [ROW FORMAT ...] SELECT ...`
pub fn parse_insert_overwrite_directory(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordInsert));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // INSERT
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordOverwrite);
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordDirectory);
  HiveDialect::parse_expression(context); // path string
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordRowFormat) {
    super::super::parse_row_format_property(context);
  }
  HiveDialect::parse_dml_query_statement(context); // SELECT ...
  context
    .builder
    .finish_node(OreqlSyntaxKind::InsertOverwriteDirectoryStatement);
}

/// Parse `ADD JAR|FILE|ARCHIVE 'resource_path'`
pub fn parse_add_resource_statement(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordAdd));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // ADD
  context.eat_next_significant_token::<HiveDialect>(); // JAR, FILE, or ARCHIVE (identifier token)
  HiveDialect::parse_expression(context); // path string
  context
    .builder
    .finish_node(OreqlSyntaxKind::AddResourceStatement);
}

/// Parse `EXPORT TABLE t [PARTITION (...)] TO 'path'`
pub fn parse_export_table_statement(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordExport));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // EXPORT
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordTable);
  HiveDialect::parse_name_reference(context); // table name
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordPartition) {
    super::super::parse_partition_spec(context);
  }
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordTo);
  HiveDialect::parse_expression(context); // 'hdfs://path'
  context
    .builder
    .finish_node(OreqlSyntaxKind::ExportTableStatement);
}

/// Parse `IMPORT [TABLE t] FROM 'path' [LOCATION 'loc']`
pub fn parse_import_table_statement(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordImport));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // IMPORT
  if context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordTable) {
    HiveDialect::parse_name_reference(context); // table name
  }
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordFrom);
  HiveDialect::parse_expression(context); // 'hdfs://path'
  if context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordLocation) {
    HiveDialect::parse_expression(context); // 'location'
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::ImportTableStatement);
}

/// Parse a FROM-first Hive DML: either `FROM src SELECT ...` or multi-insert `FROM src INSERT INTO t1 SELECT ... [INSERT INTO t2 SELECT ...]`
pub fn parse_multi_insert_statement(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordFrom));
  context.builder.start_node();
  HiveDialect::parse_from_clause(context); // FROM src [LATERAL VIEW ...]

  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordInsert) {
    // multi-insert: one or more INSERT branches share the same source table
    while context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordInsert) {
      context.eat_next_significant_token::<HiveDialect>(); // INSERT
      if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordOverwrite) {
        context.eat_next_significant_token::<HiveDialect>(); // OVERWRITE
        context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordTable);
      } else {
        context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordInto);
        context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordTable);
      }
      HiveDialect::parse_name_reference(context); // target table
      if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordPartition) {
        super::super::parse_partition_spec(context);
      }
      HiveDialect::parse_select_clause(context);
      context.parse_dispatch::<HiveDialect>(&HiveDialect::parser_config().select_post_from_clauses);
    }
    context
      .builder
      .finish_node(OreqlSyntaxKind::MultiInsertStatement);
  } else {
    // Regular FROM-first SELECT: `FROM t [WHERE ...] SELECT ...` or `FROM t SELECT ...`
    let config = HiveDialect::parser_config();
    if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordSelect) {
      HiveDialect::parse_select_clause(context);
      context.parse_dispatch::<HiveDialect>(&config.select_post_select_clauses);
      context.parse_dispatch::<HiveDialect>(&config.select_post_from_clauses);
    } else {
      context.parse_dispatch::<HiveDialect>(&config.select_post_from_clauses);
      if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordSelect) {
        HiveDialect::parse_select_clause(context);
        context.parse_dispatch::<HiveDialect>(&config.select_post_select_clauses);
        context.parse_dispatch::<HiveDialect>(&config.select_post_from_clauses);
      }
    }
    context
      .builder
      .finish_node(OreqlSyntaxKind::SelectStatement);
  }
}
