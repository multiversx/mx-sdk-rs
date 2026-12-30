use serde::{Deserialize, Serialize};

#[derive(Default, Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(untagged)]
pub enum LogData {
    #[default]
    Empty,
    String(String),
    Vec(Vec<String>),
}

impl LogData {
    /// Iterates over the data fields, in order.
    pub fn iter(&self) -> impl Iterator<Item = &str> {
        let fields: &[String] = match self {
            LogData::Empty => &[],
            LogData::String(s) => std::slice::from_ref(s),
            LogData::Vec(v) => v,
        };
        fields.iter().map(String::as_str)
    }

    pub fn for_each<F: FnMut(&str)>(&self, mut f: F) {
        match self {
            LogData::Empty => {}
            LogData::String(s) => f(s.as_str()),
            LogData::Vec(v) => v.iter().for_each(|s| f(s.as_str())),
        }
    }
}
