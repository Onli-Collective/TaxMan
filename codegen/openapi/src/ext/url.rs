use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Url(String);

impl std::ops::Deref for Url {
    type Target = String;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
