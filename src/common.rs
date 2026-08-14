use nom::branch::alt;
use nom::character::complete::{alphanumeric1, digit1, line_ending, multispace0, multispace1};
use nom::character::is_alphanumeric;
use nom::combinator::{map, not, peek};
use nom::{IResult, InputLength, Parser};
use std::fmt::{self, Display};
use std::str;
use std::str::FromStr;

use arithmetic::{arithmetic_expression, ArithmeticExpression};
use case::case_when_column;
use column::{Column, FunctionArgument, FunctionArguments, FunctionExpression};
use keywords::{escape_if_keyword, sql_keyword};
use nom::bytes::complete::{is_not, tag, tag_no_case, take, take_until, take_while1};
use nom::combinator::opt;
use nom::error::{ErrorKind, ParseError};
use nom::multi::{fold_many0, many0, many1, separated_list0};
use nom::sequence::{delimited, pair, preceded, separated_pair, terminated, tuple};
use table::Table;

#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub enum SqlType {
    Bool,
    Char(u16),
    Varchar(u16),
    Int(u16),
    UnsignedInt(u16),
    Bigint(u16),
    UnsignedBigint(u16),
    Tinyint(u16),
    UnsignedTinyint(u16),
    Blob,
    Longblob,
    Mediumblob,
    Tinyblob,
    Double,
    Float,
    Real,
    Tinytext,
    Mediumtext,
    Longtext,
    Text,
    Date,
    DateTime(u16),
    Timestamp,
    Binary(u16),
    Varbinary(u16),
    Enum(Vec<Literal>),
    Decimal(u8, u8),
}

impl fmt::Display for SqlType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { panic!("STUB: not implemented") }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub struct Real {
    pub integral: i32,
    pub fractional: i32,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub enum ItemPlaceholder {
    QuestionMark,
    DollarNumber(i32),
    ColonNumber(i32),
}

impl ToString for ItemPlaceholder {
    fn to_string(&self) -> String { panic!("STUB: not implemented") }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub enum Literal {
    Null,
    Integer(i64),
    UnsignedInteger(u64),
    FixedPoint(Real),
    String(String),
    Blob(Vec<u8>),
    CurrentTime,
    CurrentDate,
    CurrentTimestamp,
    Placeholder(ItemPlaceholder),
}

impl From<i64> for Literal {
    fn from(i: i64) -> Self { panic!("STUB: not implemented") }
}

impl From<u64> for Literal {
    fn from(i: u64) -> Self { panic!("STUB: not implemented") }
}

impl From<i32> for Literal {
    fn from(i: i32) -> Self { panic!("STUB: not implemented") }
}

impl From<u32> for Literal {
    fn from(i: u32) -> Self { panic!("STUB: not implemented") }
}

impl From<String> for Literal {
    fn from(s: String) -> Self { panic!("STUB: not implemented") }
}

impl<'a> From<&'a str> for Literal {
    fn from(s: &'a str) -> Self { panic!("STUB: not implemented") }
}

impl ToString for Literal {
    fn to_string(&self) -> String { panic!("STUB: not implemented") }
}

#[derive(Debug, Clone, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub struct LiteralExpression {
    pub value: Literal,
    pub alias: Option<String>,
}

impl From<Literal> for LiteralExpression {
    fn from(l: Literal) -> Self { panic!("STUB: not implemented") }
}

impl fmt::Display for LiteralExpression {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { panic!("STUB: not implemented") }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub enum Operator {
    Not,
    And,
    Or,
    Like,
    NotLike,
    Equal,
    NotEqual,
    Greater,
    GreaterOrEqual,
    Less,
    LessOrEqual,
    In,
    NotIn,
    Is,
}

impl Display for Operator {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { panic!("STUB: not implemented") }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub enum TableKey {
    PrimaryKey(Vec<Column>),
    UniqueKey(Option<String>, Vec<Column>),
    FulltextKey(Option<String>, Vec<Column>),
    Key(String, Vec<Column>),
}

impl fmt::Display for TableKey {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { panic!("STUB: not implemented") }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub enum FieldDefinitionExpression {
    All,
    AllInTable(String),
    Col(Column),
    Value(FieldValueExpression),
}

impl Display for FieldDefinitionExpression {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { panic!("STUB: not implemented") }
}

impl Default for FieldDefinitionExpression {
    fn default() -> FieldDefinitionExpression { panic!("STUB: not implemented") }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub enum FieldValueExpression {
    Arithmetic(ArithmeticExpression),
    Literal(LiteralExpression),
}

impl Display for FieldValueExpression {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { panic!("STUB: not implemented") }
}

#[inline]
pub fn is_sql_identifier(chr: u8) -> bool { panic!("STUB: not implemented") }

#[inline]
fn len_as_u16(len: &[u8]) -> u16 { panic!("STUB: not implemented") }

pub(crate) fn opt_delimited<I: Clone, O1, O2, O3, E: ParseError<I>, F, G, H>(
    mut first: F,
    mut second: G,
    mut third: H,
) -> impl FnMut(I) -> IResult<I, O2, E>
where
    F: Parser<I, O1, E>,
    G: Parser<I, O2, E>,
    H: Parser<I, O3, E>,
{
    move |input: I| {
        let inp = input.clone();
        match second.parse(input) {
            Ok((i, o)) => Ok((i, o)),
            _ => {
                let (inp, _) = first.parse(inp)?;
                let (inp, o2) = second.parse(inp)?;
                third.parse(inp).map(|(i, _)| (i, o2))
            },
        }
    }
}

fn precision_helper(i: &[u8]) -> IResult<&[u8], (u8, Option<u8>)> { panic!("STUB: not implemented") }

pub fn precision(i: &[u8]) -> IResult<&[u8], (u8, Option<u8>)> { panic!("STUB: not implemented") }

fn opt_signed(i: &[u8]) -> IResult<&[u8], Option<&[u8]>> { panic!("STUB: not implemented") }

fn delim_digit(i: &[u8]) -> IResult<&[u8], &[u8]> { panic!("STUB: not implemented") }

fn tiny_int(i: &[u8]) -> IResult<&[u8], SqlType> { panic!("STUB: not implemented") }

fn big_int(i: &[u8]) -> IResult<&[u8], SqlType> { panic!("STUB: not implemented") }

fn sql_int_type(i: &[u8]) -> IResult<&[u8], SqlType> { panic!("STUB: not implemented") }

fn decimal_or_numeric(i: &[u8]) -> IResult<&[u8], SqlType> { panic!("STUB: not implemented") }

fn type_identifier_first_half(i: &[u8]) -> IResult<&[u8], SqlType> { panic!("STUB: not implemented") }

fn type_identifier_second_half(i: &[u8]) -> IResult<&[u8], SqlType> { panic!("STUB: not implemented") }

pub fn type_identifier(i: &[u8]) -> IResult<&[u8], SqlType> { panic!("STUB: not implemented") }

pub fn function_argument_parser(i: &[u8]) -> IResult<&[u8], FunctionArgument> { panic!("STUB: not implemented") }

pub fn function_arguments(i: &[u8]) -> IResult<&[u8], (FunctionArgument, bool)> { panic!("STUB: not implemented") }

fn group_concat_fx_helper(i: &[u8]) -> IResult<&[u8], &[u8]> { panic!("STUB: not implemented") }

fn group_concat_fx(i: &[u8]) -> IResult<&[u8], (Column, Option<&[u8]>)> { panic!("STUB: not implemented") }

fn delim_fx_args(i: &[u8]) -> IResult<&[u8], (FunctionArgument, bool)> { panic!("STUB: not implemented") }

pub fn column_function(i: &[u8]) -> IResult<&[u8], FunctionExpression> { panic!("STUB: not implemented") }

pub fn column_identifier_no_alias(i: &[u8]) -> IResult<&[u8], Column> { panic!("STUB: not implemented") }

pub fn column_identifier(i: &[u8]) -> IResult<&[u8], Column> { panic!("STUB: not implemented") }

pub fn sql_identifier(i: &[u8]) -> IResult<&[u8], &[u8]> { panic!("STUB: not implemented") }

pub fn unsigned_number(i: &[u8]) -> IResult<&[u8], u64> { panic!("STUB: not implemented") }

pub(crate) fn eof<I: Copy + InputLength, E: ParseError<I>>(input: I) -> IResult<I, I, E> { panic!("STUB: not implemented") }

pub fn statement_terminator(i: &[u8]) -> IResult<&[u8], ()> { panic!("STUB: not implemented") }

pub fn binary_comparison_operator(i: &[u8]) -> IResult<&[u8], Operator> { panic!("STUB: not implemented") }

pub fn as_alias(i: &[u8]) -> IResult<&[u8], &str> { panic!("STUB: not implemented") }

fn field_value_expr(i: &[u8]) -> IResult<&[u8], FieldValueExpression> { panic!("STUB: not implemented") }

fn assignment_expr(i: &[u8]) -> IResult<&[u8], (Column, FieldValueExpression)> { panic!("STUB: not implemented") }

pub(crate) fn ws_sep_comma(i: &[u8]) -> IResult<&[u8], &[u8]> { panic!("STUB: not implemented") }

pub(crate) fn ws_sep_equals<'a, I>(i: I) -> IResult<I, I>
where
    I: nom::InputTakeAtPosition + nom::InputTake + nom::Compare<&'a str>,
    
    <I as nom::InputTakeAtPosition>::Item: nom::AsChar + Clone,
    
{ panic!("STUB: not implemented") }

pub fn assignment_expr_list(i: &[u8]) -> IResult<&[u8], Vec<(Column, FieldValueExpression)>> { panic!("STUB: not implemented") }

pub fn field_list(i: &[u8]) -> IResult<&[u8], Vec<Column>> { panic!("STUB: not implemented") }

pub fn field_definition_expr(i: &[u8]) -> IResult<&[u8], Vec<FieldDefinitionExpression>> { panic!("STUB: not implemented") }

pub fn table_list(i: &[u8]) -> IResult<&[u8], Vec<Table>> { panic!("STUB: not implemented") }

pub fn integer_literal(i: &[u8]) -> IResult<&[u8], Literal> { panic!("STUB: not implemented") }

fn unpack(v: &[u8]) -> i32 { panic!("STUB: not implemented") }

pub fn float_literal(i: &[u8]) -> IResult<&[u8], Literal> { panic!("STUB: not implemented") }

fn raw_string_quoted(input: &[u8], is_single_quote: bool) -> IResult<&[u8], Vec<u8>> { panic!("STUB: not implemented") }

fn raw_string_single_quoted(i: &[u8]) -> IResult<&[u8], Vec<u8>> { panic!("STUB: not implemented") }

fn raw_string_double_quoted(i: &[u8]) -> IResult<&[u8], Vec<u8>> { panic!("STUB: not implemented") }

pub fn string_literal(i: &[u8]) -> IResult<&[u8], Literal> { panic!("STUB: not implemented") }

pub fn literal(i: &[u8]) -> IResult<&[u8], Literal> { panic!("STUB: not implemented") }

pub fn literal_expression(i: &[u8]) -> IResult<&[u8], LiteralExpression> { panic!("STUB: not implemented") }

pub fn value_list(i: &[u8]) -> IResult<&[u8], Vec<Literal>> { panic!("STUB: not implemented") }

pub fn schema_table_reference(i: &[u8]) -> IResult<&[u8], Table> { panic!("STUB: not implemented") }

pub fn table_reference(i: &[u8]) -> IResult<&[u8], Table> { panic!("STUB: not implemented") }

pub fn parse_comment(i: &[u8]) -> IResult<&[u8], String> { panic!("STUB: not implemented") }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sql_identifiers() {
        let id1 = b"foo";
        let id2 = b"f_o_o";
        let id3 = b"foo12";
        let id4 = b":fo oo";
        let id5 = b"primary ";
        let id6 = b"`primary`";

        assert!(sql_identifier(id1).is_ok());
        assert!(sql_identifier(id2).is_ok());
        assert!(sql_identifier(id3).is_ok());
        assert!(sql_identifier(id4).is_err());
        assert!(sql_identifier(id5).is_err());
        assert!(sql_identifier(id6).is_ok());
    }

    fn test_opt_delimited_fn_call(i: &str) -> IResult<&[u8], &[u8]> {
        opt_delimited(tag("("), tag("abc"), tag(")"))(i.as_bytes())
    }

    #[test]
    fn opt_delimited_tests() {
        
        assert_eq!(
            test_opt_delimited_fn_call("abc"),
            IResult::Ok(("".as_bytes(), "abc".as_bytes()))
        );
        assert_eq!(
            test_opt_delimited_fn_call("(abc)"),
            IResult::Ok(("".as_bytes(), "abc".as_bytes()))
        );
        assert!(test_opt_delimited_fn_call("(abc").is_err());
        assert_eq!(
            test_opt_delimited_fn_call("abc)"),
            IResult::Ok((")".as_bytes(), "abc".as_bytes()))
        );
        assert!(test_opt_delimited_fn_call("ab").is_err());
    }

    #[test]
    fn sql_types() {
        let ok = ["bool", "integer(16)", "datetime(16)"];
        let not_ok = ["varchar"];

        let res_ok: Vec<_> = ok
            .iter()
            .map(|t| type_identifier(t.as_bytes()).unwrap().1)
            .collect();
        let res_not_ok: Vec<_> = not_ok
            .iter()
            .map(|t| type_identifier(t.as_bytes()).is_ok())
            .collect();

        assert_eq!(
            res_ok,
            vec![SqlType::Bool, SqlType::Int(16), SqlType::DateTime(16)]
        );

        assert!(res_not_ok.into_iter().all(|r| r == false));
    }

    #[test]
    fn simple_column_function() {
        let qs = b"max(addr_id)";

        let res = column_identifier(qs);
        let expected = Column {
            name: String::from("max(addr_id)"),
            alias: None,
            table: None,
            function: Some(Box::new(FunctionExpression::Max(
                FunctionArgument::Column(Column::from("addr_id")),
            ))),
        };
        assert_eq!(res.unwrap().1, expected);
    }

    #[test]
    fn simple_generic_function() {
        let qlist = ["coalesce(a,b,c)".as_bytes(), "coalesce (a,b,c)".as_bytes(), "coalesce(a ,b,c)".as_bytes(), "coalesce(a, b,c)".as_bytes()];
        for q in qlist.iter() {
            let res = column_function(q);
            let expected = FunctionExpression::Generic("coalesce".to_string(), 
                FunctionArguments::from(
                    vec!(
                        FunctionArgument::Column(Column::from("a")),
                        FunctionArgument::Column(Column::from("b")),
                        FunctionArgument::Column(Column::from("c"))
                )));
            assert_eq!(res, Ok((&b""[..], expected)));
        }
    }

    #[test]
    fn comment_data() {
        let res = parse_comment(b" COMMENT 'test'");
        assert_eq!(res.unwrap().1, "test");
    }

    #[test]
    fn literal_string_single_backslash_escape() {
        let all_escaped = br#"\0\'\"\b\n\r\t\Z\\\%\_"#;
        for quote in [&b"'"[..], &b"\""[..]].iter() {
            let quoted = &[quote, &all_escaped[..], quote].concat();
            let res = string_literal(quoted);
            let expected = Literal::String("\0\'\"\x7F\n\r\t\x1a\\%_".to_string());
            assert_eq!(res, Ok((&b""[..], expected)));
        }
    }

    #[test]
    fn literal_string_single_quote() {
        let res = string_literal(b"'a''b'");
        let expected = Literal::String("a'b".to_string());
        assert_eq!(res, Ok((&b""[..], expected)));
    }

    #[test]
    fn literal_string_double_quote() {
        let res = string_literal(br#""a""b""#);
        let expected = Literal::String(r#"a"b"#.to_string());
        assert_eq!(res, Ok((&b""[..], expected)));
    }

    #[test]
    fn terminated_by_semicolon() {
        let res = statement_terminator(b"   ;  ");
        assert_eq!(res, Ok((&b""[..], ())));
    }
}
