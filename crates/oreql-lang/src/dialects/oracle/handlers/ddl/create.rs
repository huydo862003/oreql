use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::OracleDialect;

/// Parse Oracle `CREATE [OR REPLACE] PROCEDURE name [(params)] AS|IS BEGIN ... END;`
#[inline]
pub fn parse_oracle_create_procedure(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // CREATE
  if context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordOr) {
    context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordReplace);
  }
  context.eat_next_significant_token::<OracleDialect>(); // PROCEDURE
  OracleDialect::parse_function_reference(context);
  if context.eat_if::<OracleDialect>(OreqlSyntaxKind::LParen) {
    if !context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::RParen) {
      loop {
        context.builder.start_node();
        OracleDialect::parse_identifier(context);
        if matches!(
          context.next_significant_kind::<OracleDialect>(),
          OreqlSyntaxKind::KeywordIn | OreqlSyntaxKind::KeywordOut | OreqlSyntaxKind::KeywordInout
        ) {
          context.eat_next_significant_token::<OracleDialect>();
        }
        OracleDialect::parse_data_type(context);
        context
          .builder
          .finish_node(OreqlSyntaxKind::ColumnDefinition);
        if !context.eat_if::<OracleDialect>(OreqlSyntaxKind::Comma) {
          break;
        }
      }
    }
    context.eat_if::<OracleDialect>(OreqlSyntaxKind::RParen);
  }
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordAs);
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordIs);
  if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::KeywordBegin) {
    context.builder.start_node();
    context.eat_next_significant_token::<OracleDialect>(); // BEGIN
    if context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordNull) {
      context.eat_if::<OracleDialect>(OreqlSyntaxKind::Semicolon);
    } else {
      while !matches!(
        context.next_significant_kind::<OracleDialect>(),
        OreqlSyntaxKind::KeywordEnd | OreqlSyntaxKind::Eof
      ) {
        OracleDialect::parse_statement(context);
        context.eat_if::<OracleDialect>(OreqlSyntaxKind::Semicolon);
      }
    }
    context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordEnd);
    context.builder.finish_node(OreqlSyntaxKind::BeginStatement);
  }
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::Semicolon);
  context
    .builder
    .finish_node(OreqlSyntaxKind::CreateProcedureStatement);
}

/// Parse Oracle `CREATE [PUBLIC] DATABASE LINK name ...`
#[inline]
pub fn parse_oracle_create_database_link(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // CREATE
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordPublic);
  context.eat_next_significant_token::<OracleDialect>(); // DATABASE
  context.eat_next_significant_token::<OracleDialect>(); // LINK
  OracleDialect::parse_table_reference(context);
  if context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordConnect) {
    context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordTo);
    OracleDialect::parse_identifier(context);
    if context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordIdentified) {
      context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordBy);
      OracleDialect::parse_identifier(context);
    }
  }
  if context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordUsing) {
    OracleDialect::parse_expression(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::CreateDatabaseLinkStatement);
}

/// Parse Oracle `CREATE [OR REPLACE] [PUBLIC] SYNONYM name FOR target`
#[inline]
pub fn parse_oracle_create_synonym(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // CREATE
  if context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordOr) {
    context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordReplace);
  }
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordPublic);
  context.eat_next_significant_token::<OracleDialect>(); // SYNONYM
  OracleDialect::parse_table_reference(context);
  context.expect::<OracleDialect>(
    OreqlSyntaxKind::KeywordFor,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "FOR" },
  );
  OracleDialect::parse_table_reference(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::CreateSynonymStatement);
}
