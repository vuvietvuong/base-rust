use rocket::serde::{Deserialize};

#[derive(Deserialize)]
pub struct VerifyRequest {
    pub token: String,
}