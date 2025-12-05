use rocket::serde::Serialize;

use rocket::response::{Responder, Response};
use rocket::serde::json::Json;
use rocket::Request;

#[derive(Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub message: String,
    pub data: Option<T>,
}

impl<T> ApiResponse<T> {
    pub fn success(message: &str, data: T) -> ApiResponse<T> {
        ApiResponse {
            success: true,
            message: message.to_string(),
            data: Some(data),
        }
    }

    #[allow(dead_code)]
    pub fn error(message: &str) -> ApiResponse<T> {
        ApiResponse {
            success: false,
            message: message.to_string(),
            data: None,
        }
    }
}

// Implement Responder to support returning HTTP status with the response
impl<'r, T: Serialize> Responder<'r, 'static> for ApiResponse<T> {
    fn respond_to(self, req: &'r Request<'_>) -> rocket::response::Result<'static> {
        let json = Json(self);
        Response::build_from(json.respond_to(req)?)
            .header(rocket::http::ContentType::JSON)
            .ok()
    }
}
