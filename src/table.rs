use std::fmt;
use std::str;

use keywords::escape_if_keyword;

#[derive(Clone, Debug, Default, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub struct Table {
    pub name: String,
    pub alias: Option<String>,
    pub schema: Option<String>,
}

impl fmt::Display for Table {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { panic!("STUB: not implemented") }
}

impl<'a> From<&'a str> for Table {
    fn from(t: &str) -> Table { panic!("STUB: not implemented") }
}
impl<'a> From<(&'a str, &'a str)> for Table {
    fn from(t: (&str, &str)) -> Table { panic!("STUB: not implemented") }
}
