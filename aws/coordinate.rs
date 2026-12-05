use coordinate::launch::aws::aws_app;
use lambda_http::{Error, run};

#[tokio::main]
async fn main() -> Result<(), Error> {
    let app = aws_app().await?;
    run(app).await
}
