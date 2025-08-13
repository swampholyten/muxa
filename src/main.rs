use muxa::{app::run, errors::Result};

#[tokio::main]
async fn main() -> Result<()> {
    run().await?;
    Ok(())
}
