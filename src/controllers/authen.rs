use rocket::serde::json::Json;
use rocket::http::Status;
use rocket::State;
use crate::common::response::ApiResponse;
use crate::utils::jwt::create_jwt;
use crate::dto::login_request_dto::LoginRequest;
use crate::dto::login_response_dto::LoginResponse;
// use crate::dto::verify_request_dto::VerifyRequest;
use bcrypt::verify;
use rocket::figment::Figment;

// Dummy user data (for real applications, query the database)
const DUMMY_USERNAME: &str = "user1";
const DUMMY_PASSWORD_HASH: &str = "$2b$12$e4R.fzEM3KrKv6Y4t.FaXeAGSLu9v3b4FUErXFRvMZCjBZUnPoU1K";  // bcrypt hash of "password"

// Login route for authentication
#[post("/login", format = "json", data = "<login>")]
pub fn login(login: Json<LoginRequest>, figment: &State<Figment>) -> (Status, Json<ApiResponse<Vec<LoginResponse>>>) {
    // Validate user (in a real-world scenario, this would query a database)
    if login.username == DUMMY_USERNAME {
        // Verify the password
        if verify(&login.password, DUMMY_PASSWORD_HASH).unwrap_or(false) {
            // Create JWT token
            let token = create_jwt(&login.username, figment);
            let jwt_token = vec![
                LoginResponse { access_token: token.clone(), refresh_token: token }
            ];

            // Build response
            let response = ApiResponse::success("Login success", jwt_token);
            return (Status::Accepted, Json(response));
        }
    }

    // If authentication fails
    let error_response = ApiResponse::success(
        "Login failed",
        vec![LoginResponse {
            access_token: "".to_string(),
            refresh_token: "".to_string(),
        }]
    );
    (Status::Unauthorized, Json(error_response))
}

// #[post("/verify", format = "json", data="<verify>")]
// pub fn verify(verify: Json<VerifyRequest>) -> Json<String> {
//     println!("Token: {}", verify.token);
//     Json("Token verified".to_string())
// }

pub fn routes() -> Vec<rocket::Route> {
    routes![login]
}
