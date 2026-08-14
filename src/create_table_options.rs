use nom::character::complete::{alphanumeric1, multispace0, multispace1};

use common::{integer_literal, sql_identifier, string_literal, ws_sep_comma, ws_sep_equals};
use nom::branch::alt;
use nom::bytes::complete::{tag, tag_no_case};
use nom::combinator::{map, opt};
use nom::multi::separated_list0;
use nom::sequence::tuple;
use nom::IResult;

pub fn table_options(i: &[u8]) -> IResult<&[u8], ()> { panic!("STUB: not implemented") }

fn table_options_separator(i: &[u8]) -> IResult<&[u8], ()> { panic!("STUB: not implemented") }

fn create_option(i: &[u8]) -> IResult<&[u8], ()> { panic!("STUB: not implemented") }

pub fn create_option_equals_pair<'a, I, O1, O2, F, G>(
    mut first: F,
    mut second: G,
) -> impl FnMut(I) -> IResult<I, ()>
where
    F: FnMut(I) -> IResult<I, O1>,
    G: FnMut(I) -> IResult<I, O2>,
    I: nom::InputTakeAtPosition + nom::InputTake + nom::Compare<&'a str>,
    <I as nom::InputTakeAtPosition>::Item: nom::AsChar + Clone,
{
    move |i: I| {
        let (i, _o1) = first(i)?;
        let (i, _) = ws_sep_equals(i)?;
        let (i, _o2) = second(i)?;
        Ok((i, ()))
    }
}

fn create_option_type(i: &[u8]) -> IResult<&[u8], ()> { panic!("STUB: not implemented") }

fn create_option_pack_keys(i: &[u8]) -> IResult<&[u8], ()> { panic!("STUB: not implemented") }

fn create_option_engine(i: &[u8]) -> IResult<&[u8], ()> { panic!("STUB: not implemented") }

fn create_option_auto_increment(i: &[u8]) -> IResult<&[u8], ()> { panic!("STUB: not implemented") }

fn create_option_default_charset(i: &[u8]) -> IResult<&[u8], ()> { panic!("STUB: not implemented") }

fn create_option_collate(i: &[u8]) -> IResult<&[u8], ()> { panic!("STUB: not implemented") }

fn create_option_comment(i: &[u8]) -> IResult<&[u8], ()> { panic!("STUB: not implemented") }

fn create_option_max_rows(i: &[u8]) -> IResult<&[u8], ()> { panic!("STUB: not implemented") }

fn create_option_avg_row_length(i: &[u8]) -> IResult<&[u8], ()> { panic!("STUB: not implemented") }

fn create_option_row_format(i: &[u8]) -> IResult<&[u8], ()> { panic!("STUB: not implemented") }

fn create_option_key_block_size(i: &[u8]) -> IResult<&[u8], ()> { panic!("STUB: not implemented") }

#[cfg(test)]
mod tests {
    use super::*;

    fn should_parse_all(qstring: &str) {
        assert_eq!(Ok((&b""[..], ())), table_options(qstring.as_bytes()))
    }

    #[test]
    fn create_table_option_list_empty() {
        should_parse_all("");
    }

    #[test]
    fn create_table_option_list() {
        should_parse_all(
            "ENGINE=InnoDB AUTO_INCREMENT=44782967 \
             DEFAULT CHARSET=binary ROW_FORMAT=COMPRESSED KEY_BLOCK_SIZE=8",
        );
    }

    #[test]
    fn create_table_option_list_commaseparated() {
        should_parse_all("AUTO_INCREMENT=1,ENGINE=,KEY_BLOCK_SIZE=8");
    }
}
