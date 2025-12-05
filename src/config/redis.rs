use redis::Client;
use redis::RedisError;

pub async fn get_redis_connection(add : &str, port : &str) -> Result<redis::Connection, RedisError> {
    let client = Client::open(format!("redis://{}:{}", add, port))?;
    match client.get_connection() {
        Ok(con) => {
            println!("Redis connection established");
            Ok(con)
        }
        Err(e) => {
            eprintln!("Failed to establish Redis connection: {:?}", e);
            Err(e)
        }
    }
}