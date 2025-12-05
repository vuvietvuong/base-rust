use rocket::serde::json::Json;
use rocket::http::Status;
use crate::services::user_service;
use crate::models::user::User;
use crate::common::response::ApiResponse;


#[get("/")]
pub fn get_users() -> (Status, Json<ApiResponse<Vec<User>>>) {
    let users = user_service::get_all_users();
    // Wrap ApiResponse in Json to properly return the expected result
    // Json(ApiResponse::success("Users retrieved successfully", users))
    (Status::Accepted, Json(ApiResponse::success("Users retrieved successfully", users)))
}

#[post("/", format = "json", data = "<user>")]
pub fn create_user(user: Json<User>) -> Json<User> {
    let new_user = user_service::create_user(user.into_inner());
    Json(new_user)
}

pub fn routes() -> Vec<rocket::Route> {
    routes![get_users, create_user]
}
