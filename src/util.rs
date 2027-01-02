//! Serde helpers shared by the models.

use serde::{Deserialize, Serialize};

/// A field the API sends as a string or as an array of strings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum OneOrMany {
    /// A single value.
    One(String),
    /// Several values.
    Many(Vec<String>),
}

impl OneOrMany {
    /// The values as a slice, whichever form was sent.
    ///
    /// # Examples
    ///
    /// ```
    /// use sportdbdev::models::OneOrMany;
    ///
    /// assert_eq!(OneOrMany::One("Goal".into()).as_slice(), ["Goal"]);
    /// ```
    pub fn as_slice(&self) -> &[String] {
        match self {
            Self::One(value) => std::slice::from_ref(value),
            Self::Many(values) => values,
        }
    }
}
