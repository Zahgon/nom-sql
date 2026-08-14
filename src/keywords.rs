use common::eof;
use nom::branch::alt;
use nom::bytes::complete::{tag, tag_no_case};
use nom::combinator::peek;
use nom::sequence::terminated;
use nom::IResult;

fn keyword_follow_char(i: &[u8]) -> IResult<&[u8], &[u8]> { panic!("STUB: not implemented") }

fn keyword_a_to_c(i: &[u8]) -> IResult<&[u8], &[u8]> { panic!("STUB: not implemented") }

fn keyword_c_to_e(i: &[u8]) -> IResult<&[u8], &[u8]> { panic!("STUB: not implemented") }

fn keyword_e_to_i(i: &[u8]) -> IResult<&[u8], &[u8]> { panic!("STUB: not implemented") }

fn keyword_i_to_o(i: &[u8]) -> IResult<&[u8], &[u8]> { panic!("STUB: not implemented") }

fn keyword_o_to_s(i: &[u8]) -> IResult<&[u8], &[u8]> { panic!("STUB: not implemented") }

fn keyword_s_to_z(i: &[u8]) -> IResult<&[u8], &[u8]> { panic!("STUB: not implemented") }

pub fn sql_keyword(i: &[u8]) -> IResult<&[u8], &[u8]> { panic!("STUB: not implemented") }

pub fn escape_if_keyword(s: &str) -> String { panic!("STUB: not implemented") }
