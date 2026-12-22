use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::OracleDialect;

/// [Dispatch handler] Parse Oracle `CREATE [OR REPLACE] PROCEDURE name [(params)] AS|IS BEGIN ... END;`
#[inline]
pub fn parse_oracle_create_procedure(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // CREATE
  if context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordOr) {
    context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordReplace);
  }
  // Optional EDITIONABLE / NONEDITIONABLE modifier
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordEditionable);
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordNoneditionable);
  context.eat_next_significant_token::<OracleDialect>(); // PROCEDURE
  OracleDialect::parse_name_reference(context);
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
  // Optional AUTHID {DEFINER|CURRENT_USER}
  // AUTHID is not a keyword so appears as Identifier; DEFINER is Identifier, CURRENT_USER is a keyword
  // After the parameter list, only AUTHID can appear before AS/IS in Oracle
  if context.next_significant_kind::<OracleDialect>() == OreqlSyntaxKind::Identifier {
    context.eat_next_significant_token::<OracleDialect>(); // AUTHID (or any identifier)
    // consume the value: DEFINER (identifier) or CURRENT_USER (keyword)
    if matches!(
      context.next_significant_kind::<OracleDialect>(),
      OreqlSyntaxKind::Identifier | OreqlSyntaxKind::KeywordCurrentUser
    ) {
      context.eat_next_significant_token::<OracleDialect>();
    }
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
