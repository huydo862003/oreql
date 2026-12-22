use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::DatabricksDialect;

/// [Dispatch handler] Parse `EXECUTE IMMEDIATE sql_string [INTO var] [USING expr AS name [, ...]]`
pub fn parse_databricks_execute_immediate(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(KeywordExecute));
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // EXECUTE
  context.eat_if::<DatabricksDialect>(KeywordImmediate); // IMMEDIATE
  DatabricksDialect::parse_expression(context); // sql_string
  // Optional INTO var
  if context.eat_if::<DatabricksDialect>(KeywordInto) {
    DatabricksDialect::parse_name_reference(context); // variable
  }
  // Optional USING expr AS name [, ...]
  if context.eat_if::<DatabricksDialect>(KeywordUsing) {
    DatabricksDialect::parse_expression(context);
    if context.eat_if::<DatabricksDialect>(KeywordAs) {
      DatabricksDialect::parse_identifier(context);
    }
    while context.eat_if::<DatabricksDialect>(Comma) {
      DatabricksDialect::parse_expression(context);
      if context.eat_if::<DatabricksDialect>(KeywordAs) {
        DatabricksDialect::parse_identifier(context);
      }
    }
  }
  context.builder.finish_node(ExecuteImmediateStatement);
}

/// [Dispatch handler] Parse `DECLARE [OR REPLACE] VARIABLE v type [DEFAULT expr]`
pub fn parse_databricks_declare_variable(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(KeywordDeclare));
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // DECLARE
  if context.is_at_significant_kind::<DatabricksDialect>(KeywordOr) {
    context.eat_next_significant_token::<DatabricksDialect>(); // OR
    context.eat_next_significant_token::<DatabricksDialect>(); // REPLACE
  }
  context.eat_if::<DatabricksDialect>(KeywordVariable); // VARIABLE
  DatabricksDialect::parse_name_reference(context); // variable name
  // type
  if !context.is_at_statement_end::<DatabricksDialect>()
    && !context.is_at_significant_kind::<DatabricksDialect>(KeywordDefault)
  {
    DatabricksDialect::parse_data_type(context);
  }
  // Optional DEFAULT expr
  if context.eat_if::<DatabricksDialect>(KeywordDefault) {
    DatabricksDialect::parse_expression(context);
  }
  context.builder.finish_node(DeclareVariableStatement);
}

/// [Dispatch handler] Parse `COPY INTO t FROM 'path' [FILEFORMAT = fmt] [FORMAT_OPTIONS (...)] [COPY_OPTIONS (...)]`
pub fn parse_databricks_copy_into(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(KeywordCopy));
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // COPY
  context.eat_if::<DatabricksDialect>(KeywordInto); // INTO
  DatabricksDialect::parse_name_reference(context); // table
  context.eat_if::<DatabricksDialect>(KeywordFrom); // FROM
  DatabricksDialect::parse_expression(context); // 'path'
  // Optional clauses: FILEFORMAT = fmt, FORMAT_OPTIONS (...), COPY_OPTIONS (...), PATTERN = str,
  while !context.is_at_statement_end::<DatabricksDialect>() {
    context.eat_next_significant_token::<DatabricksDialect>();
  }
  context.builder.finish_node(CopyIntoStatement);
}

/// [Dispatch handler] Parse `CONVERT TO DELTA path [NO STATISTICS]`
pub fn parse_databricks_convert_to_delta(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(KeywordConvert));
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // CONVERT
  context.eat_if::<DatabricksDialect>(KeywordTo); // TO
  context.eat_if::<DatabricksDialect>(KeywordDelta); // DELTA
  DatabricksDialect::parse_expression(context); // path
  // Optional NO STATISTICS
  if context.is_at_significant_kind::<DatabricksDialect>(KeywordNo) {
    context.eat_next_significant_token::<DatabricksDialect>(); // NO
    context.eat_next_significant_token::<DatabricksDialect>(); // STATISTICS
  }
  context.builder.finish_node(ConvertToDeltaStatement);
}

/// [Dispatch handler] Parse `REORG TABLE t APPLY (PURGE)`
pub fn parse_databricks_reorg_table(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(KeywordReorg));
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // REORG
  context.eat_if::<DatabricksDialect>(KeywordTable); // TABLE
  DatabricksDialect::parse_name_reference(context); // t
  if context.is_at_significant_kind::<DatabricksDialect>(KeywordApply) {
    context.eat_next_significant_token::<DatabricksDialect>(); // APPLY
    if context.is_at_significant_kind::<DatabricksDialect>(LParen) {
      DatabricksDialect::parse_atom(context); // (PURGE)
    }
  }
  context.builder.finish_node(ReorgTableStatement);
}

/// [Dispatch handler] Parse `GENERATE manifest_type FOR TABLE t`
pub fn parse_databricks_generate(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(KeywordGenerate));
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // GENERATE
  DatabricksDialect::parse_identifier(context); // manifest type (Identifier)
  if context.is_at_significant_kind::<DatabricksDialect>(KeywordFor) {
    context.eat_next_significant_token::<DatabricksDialect>(); // FOR
    context.eat_if::<DatabricksDialect>(KeywordTable); // TABLE
    DatabricksDialect::parse_name_reference(context); // t
  }
  context.builder.finish_node(GenerateStatement);
}

/// [Dispatch handler] Parse `FSCK REPAIR TABLE t [DRY RUN]`
pub fn parse_databricks_fsck_repair(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(KeywordFsck));
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // FSCK
  context.eat_if::<DatabricksDialect>(KeywordRepair); // REPAIR
  context.eat_if::<DatabricksDialect>(KeywordTable); // TABLE
  DatabricksDialect::parse_name_reference(context); // t
  // Optional DRY RUN
  if context.is_at_significant_kind::<DatabricksDialect>(KeywordDry) {
    context.eat_next_significant_token::<DatabricksDialect>(); // DRY
    context.eat_next_significant_token::<DatabricksDialect>(); // RUN
  }
  context.builder.finish_node(FsckRepairStatement);
}

/// [Dispatch handler] Parse `CREATE BLOOMFILTER INDEX ON TABLE t FOR COLUMNS (col)`
pub fn parse_databricks_create_bloomfilter_index(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(KeywordCreate));
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // CREATE
  context.eat_if::<DatabricksDialect>(KeywordBloomfilter); // BLOOMFILTER
  context.eat_if::<DatabricksDialect>(KeywordIndex); // INDEX
  context.eat_if::<DatabricksDialect>(KeywordOn); // ON
  context.eat_if::<DatabricksDialect>(KeywordTable); // TABLE
  DatabricksDialect::parse_name_reference(context); // t
  if context.is_at_significant_kind::<DatabricksDialect>(KeywordFor) {
    context.eat_next_significant_token::<DatabricksDialect>(); // FOR
    context.eat_if::<DatabricksDialect>(KeywordColumns); // COLUMNS
    if context.is_at_significant_kind::<DatabricksDialect>(LParen) {
      DatabricksDialect::parse_atom(context); // (col)
    }
  }
  context.builder.finish_node(CreateBloomfilterIndexStatement);
}

/// [Dispatch handler] Parse `DROP BLOOMFILTER INDEX ON TABLE t FOR COLUMNS (col)`
pub fn parse_databricks_drop_bloomfilter_index(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(KeywordDrop));
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // DROP
  context.eat_if::<DatabricksDialect>(KeywordBloomfilter); // BLOOMFILTER
  context.eat_if::<DatabricksDialect>(KeywordIndex); // INDEX
  context.eat_if::<DatabricksDialect>(KeywordOn); // ON
  context.eat_if::<DatabricksDialect>(KeywordTable); // TABLE
  DatabricksDialect::parse_name_reference(context); // t
  if context.is_at_significant_kind::<DatabricksDialect>(KeywordFor) {
    context.eat_next_significant_token::<DatabricksDialect>(); // FOR
    context.eat_if::<DatabricksDialect>(KeywordColumns); // COLUMNS
    if context.is_at_significant_kind::<DatabricksDialect>(LParen) {
      DatabricksDialect::parse_atom(context); // (col)
    }
  }
  context.builder.finish_node(DropBloomfilterIndexStatement);
}

/// [Dispatch handler] Parse `DISPLAY t` (Databricks notebook display command)
pub fn parse_databricks_display(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(KeywordDisplay));
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // DISPLAY
  if !context.is_at_statement_end::<DatabricksDialect>() {
    DatabricksDialect::parse_name_reference(context); // target
  }
  context.builder.finish_node(DisplayStatement);
}
