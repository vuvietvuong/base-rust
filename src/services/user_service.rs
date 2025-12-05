use crate::models::user::User;
pub fn get_all_users() -> Vec<User> {
    vec![
        User { id: 1, name: "John Doe".to_string() },
        User { id: 2, name: "Jane Doe".to_string() },
    ]
}

pub fn create_user(new_user: User) -> User {
    User {
        id: 3, // You can generate a real ID in a real app
        name: new_user.name,
    }
}
