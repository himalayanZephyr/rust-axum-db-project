use tokio::fs;

pub async fn text() -> String {
    fs::read_to_string("odyssey.txt")
        .await
        .unwrap_or("No file found".to_string())
}
