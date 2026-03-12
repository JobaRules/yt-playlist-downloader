# 🎓 Objetivo do Projeto

## 📚 Projeto de Estudo

Este projeto faz parte da minha jornada aprendendo **Rust** e **desenvolvimento de ferramentas CLI**.

Este projeto foi criado com o objetivo de **aprender e praticar**:

* 🦀 **Rust**
* 🧰 desenvolvimento de **CLI tools**
* 🧠 organização de projetos Rust
* 🌍 publicação de projetos no **GitHub**
* 🧾 escrita de documentação (`README.md`)
* 🔧 uso de dependências do ecossistema Rust

A ideia é evoluir o projeto gradualmente enquanto estudo:

* criação de ferramentas de terminal
* manipulação de processos do sistema
* download e automação
* boas práticas de versionamento com Git

Este repositório também serve como **referência de aprendizado para iniciantes em Rust**.

Se você também está aprendendo Rust, fique à vontade para:

* explorar o código
* sugerir melhorias
* abrir issues
* contribuir com Pull Requests

# 🎬 YouTube Playlist Downloader (Rust)

CLI em **Rust** para baixar **playlists do YouTube** na melhor resolução disponível ou escolhendo manualmente.

O programa usa **yt-dlp** para garantir compatibilidade com o YouTube e fornece uma interface CLI simples feita em Rust.

---

# 🚀 Funcionalidades

* 📺 Download de **playlist inteira**
* 🎥 Download na **melhor qualidade disponível**
* ⚙️ Escolha manual de resolução
* 📁 Organização automática por playlist
* 🦀 CLI feita em **Rust**
* ⚡ Suporte a **ffmpeg para juntar vídeo + áudio**

---

# 🦀 Tecnologias utilizadas

* Rust
* yt-dlp
* ffmpeg

Crates utilizadas:

* clap
* tokio
* dialoguer
* indicatif
* anyhow

---

# 📦 Instalação

## 1️⃣ Instalar Rust

Instale o Rust usando:

https://rustup.rs/

Depois verifique:

```bash
rustc --version
cargo --version
```

---

# 2️⃣ Instalar dependências do sistema

O programa depende de **yt-dlp** e **ffmpeg**.

## Linux (Ubuntu / Debian)

```bash
sudo apt update
sudo apt install yt-dlp ffmpeg
```

## macOS (Homebrew)

```bash
brew install yt-dlp
brew install ffmpeg
```

## Windows (Winget)

```bash
winget install yt-dlp
winget install ffmpeg
```

Verifique:

```bash
yt-dlp --version
ffmpeg -version
```

---

# 📥 Clonar o projeto

```bash
git clone https://github.com/JobaRules/yt-playlist-downloader.git

cd yt-playlist-downloader
```

---

# ⚙️ Compilar

```bash
cargo build --release
```

O binário será criado em:

```
target/release/yt_playlist_downloader
```

---

# ▶️ Executar

## Baixar playlist na melhor qualidade

```bash
cargo run -- \
"https://youtube.com/playlist?list=XXXX" \
--best
```

---

## Escolher resolução manualmente

```bash
cargo run -- \
"https://youtube.com/playlist?list=XXXX"
```

Menu exibido:

```
Escolha a resolução

> best
  1080p
  720p
  480p
  360p
```

---

# 📂 Estrutura de saída

Os vídeos são organizados automaticamente:

```
downloads/
   Nome da Playlist/
      video1.mp4
      video2.mp4
      video3.mp4
```

---

# 📁 Estrutura do projeto

```
yt-playlist-downloader
│
├── Cargo.toml
├── README.md
└── src
    └── main.rs
```

---

# 🧠 Como funciona

O programa:

1. Recebe a URL da playlist
2. Permite escolher qualidade
3. Executa **yt-dlp**
4. Usa **ffmpeg** para unir áudio e vídeo
5. Salva os arquivos organizados

---

# 📌 Exemplo de uso

```bash
cargo run -- \
"https://youtube.com/playlist?list=PL123456" \
--best
```

Resultado:

```
downloads/
   Curso Rust/
      video1.mp4
      video2.mp4
      video3.mp4
```

---

# 🛠 Melhorias futuras

* [ ] Download de **canal inteiro**
* [ ] Download **somente áudio (mp3)**
* [ ] Downloads paralelos
* [ ] Interface TUI
* [ ] Barra de progresso detalhada
* [ ] API REST para downloads

---

# 🤝 Contribuindo

Contribuições são bem-vindas.

1. Fork do projeto
2. Crie uma branch

```bash
git checkout -b feature/nova-feature
```

3. Commit

```bash
git commit -m "nova feature"
```

4. Push

```bash
git push origin feature/nova-feature
```

5. Abra um Pull Request

---

# 📄 Licença

Este projeto está sob a licença **MIT**.

---

# ⭐ Apoie o projeto

Se este projeto te ajudou, deixe uma ⭐ no repositório.
