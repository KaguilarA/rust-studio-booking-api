#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    studio_booking_api::api::server::run().await
}
