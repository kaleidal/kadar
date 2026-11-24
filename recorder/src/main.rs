mod clip;
mod encode;
#[cfg(target_os = "linux")]
mod linux;
mod mp4;
mod replay;
mod settings;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let settings = settings::Settings::load()?;
    #[cfg(target_os = "linux")]
    linux::run(settings).await
}
