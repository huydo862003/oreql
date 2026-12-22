use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

/// [Override] Parse T-SQL DECLARE statement, adding support for table variable syntax:
/// `DECLARE @t TABLE (col defs...)` in addition to standard cursor/typed variable forms
pub fn parse_tsql_declare_statement(context: &mut ParserContext<'_>) {
  // Detect DECLARE {action} HANDLER FOR ... (MySQL PSM form: not T-SQL, but kept for safety)
  if context.peek_nth_significant_token::<TsqlDialect>(2).kind == OreqlSyntaxKind::KeywordHandler {
    TsqlDialect::parse_declare_handler_statement(context);
    return;
  }

  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // DECLARE
  TsqlDialect::parse_identifier(context); // @varname

  if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::KeywordTable) {
    // DECLARE @t TABLE (...): inline table type with column definitions
    context.builder.start_node();
    context.eat_next_significant_token::<TsqlDialect>(); // TABLE
    TsqlDialect::parse_create_table_schema(context);
    context.builder.finish_node(OreqlSyntaxKind::DataType);
  } else {
    // Handle cursor scrollability attributes before CURSOR keyword
    if matches!(
      context.next_significant_kind::<TsqlDialect>(),
      OreqlSyntaxKind::KeywordSensitive
        | OreqlSyntaxKind::KeywordInsensitive
        | OreqlSyntaxKind::KeywordAsensitive
    ) {
      context.eat_next_significant_token::<TsqlDialect>();
    }
    if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordNo) {
      context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordScroll);
    } else {
      context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordScroll);
    }

    if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordCursor) {
      // DECLARE @cursor CURSOR [FOR query]
      if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordFor) {
        TsqlDialect::parse_dml_query_statement(context);
      }
    } else if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordCondition) {
      // DECLARE name CONDITION [FOR SQLSTATE ['VALUE'] 'sqlstate_value']
      if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordFor) {
        if context
          .next_significant_kind::<TsqlDialect>()
          .is_can_be_identifier_group()
        {
          context.eat_next_significant_token::<TsqlDialect>();
          context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordValue);
        }
        if matches!(
          context.next_significant_kind::<TsqlDialect>(),
          OreqlSyntaxKind::String | OreqlSyntaxKind::Number
        ) {
          context.eat_next_significant_token::<TsqlDialect>();
        }
      }
    } else {
      // DECLARE @var [AS] data_type [= expr | DEFAULT expr] [, @var2 ...]
      loop {
        context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordAs);
        TsqlDialect::parse_data_type(context);
        if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordDefault)
          || context.eat_if::<TsqlDialect>(OreqlSyntaxKind::Eq)
        {
          TsqlDialect::parse_expression(context);
        }
        if !context.eat_if::<TsqlDialect>(OreqlSyntaxKind::Comma) {
          break;
        }
        TsqlDialect::parse_identifier(context);
      }
    }
  }

  context
    .builder
    .finish_node(OreqlSyntaxKind::DeclareStatement);
}
