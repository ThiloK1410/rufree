use serde::{Deserialize, Serialize};

#[cfg_attr(feature = "backend", derive(Serialize))]
#[cfg_attr(feature = "frontend", derive(Deserialize))]
pub struct User {
    pub id: String,
    pub name: String
}

#[cfg_attr(feature = "backend", derive(Deserialize))]
#[cfg_attr(feature = "frontend", derive(Serialize))]
pub struct NewUser {
    pub name: String
}