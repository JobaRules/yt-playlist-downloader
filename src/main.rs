use anyhow::{Result, anyhow};
use clap::Parser;
use dialoguer::{Select, theme::ColorfulTheme};
use indicatif::{ProgressBar, ProgressStyle};
use std::process::Command;

#[derive(Parser, Debug)]
#[command(author, version, about)]
struct Args {
    /// URL da playlist
    url: String,

    /// Pasta de saída
    #[arg(short, long, default_value = "downloads")]
    output: String,

    /// Baixar melhor qualidade automaticamente
    #[arg(short, long)]
    best: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    let url = normalize_url(&args.url);

    let quality = if args.best {
        "bestvideo+bestaudio/best".to_string()
    } else {
        choose_quality()?
    };

    println!("Qualidade selecionada: {}", quality);

    download_playlist(&url, &args.output, &quality)?;

    Ok(())
}

// Função para escolher a qualidade de download
fn choose_quality() -> Result<String> {
    let qualities = vec!["bestvideo+bestaudio/best", "1080p", "720p", "480p", "360p"];

    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Escolha a resolução")
        .items(&qualities)
        .default(0)
        .interact()?;

    let format = match qualities[selection] {
        "1080p" => "bestvideo[height<=1080]+bestaudio/best",
        "720p" => "bestvideo[height<=720]+bestaudio/best",
        "480p" => "bestvideo[height<=480]+bestaudio/best",
        "360p" => "bestvideo[height<=360]+bestaudio/best",
        _ => "bestvideo+bestaudio/best",
    };

    Ok(format.to_string())
}

// Função para baixar a playlist usando yt-dlp
fn download_playlist(url: &str, output: &str, quality: &str) -> Result<()> {
    let pb = ProgressBar::new_spinner();
    pb.set_style(ProgressStyle::default_spinner().template("{spinner:.green} {msg}")?);

    pb.set_message("Baixando playlist...");

    ensure_yt_dlp_available()?;

    // Executa o comando yt-dlp para baixar a playlist com a qualidade selecionada
    let status = Command::new("yt-dlp")
        .arg("-f")
        .arg(quality)
        .arg("-o")
        .arg(format!("{}/%(playlist_title)s/%(title)s.%(ext)s", output))
        .arg(url)
        .arg("--yes-playlist")
        .arg("--merge-output-format")
        .arg("mp4")
        .status()?;

    pb.finish_and_clear();

    if !status.success() {
        return Err(anyhow!("Erro ao baixar playlist"));
    }

    println!("Download concluído!");

    Ok(())
}

// Verifica se o yt-dlp está disponível no PATH
fn ensure_yt_dlp_available() -> Result<()> {
    let status = Command::new("yt-dlp").arg("--version").status();

    match status {
        Ok(status) if status.success() => Ok(()),
        _ => Err(anyhow!(
            "O comando 'yt-dlp' não foi encontrado no PATH. Instale com: brew install yt-dlp ffmpeg"
        )),
    }
}

// Normaliza a URL, removendo caracteres de escape
// Isso é útil para evitar problemas com URLs que contêm caracteres de escape, como \? ou \&, que podem ser inseridos acidentalmente ao copiar e colar a URL.
// Escape significa que o caractere seguinte deve ser tratado literalmente, e não como um caractere especial. Por exemplo, \? seria interpretado como um ponto de interrogação literal, em vez de iniciar uma query string. Ao remover esses caracteres de escape, garantimos que a URL seja processada corretamente pelo yt-dlp.
fn normalize_url(input: &str) -> String {
    // Remove caracteres de escape comuns usados em URLs, como \?, \&, \=
    input
        .replace(r#"\?"#, "?")
        .replace(r#"\&"#, "&")
        .replace(r#"\="#, "=")
}
