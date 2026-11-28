# Gamelife RPG (Rust + Tauri v2)

Aplicativo desktop local em **Rust + Tauri v2** (`v0.3.0`) para transformar sua rotina em campanha: barra lateral fixa, 10 abas separadas, tela de boas-vindas com avatar customizável (importação e recorte circular de foto), mapa orbital 3D interativo, linha do tempo diária, tarefas em linguagem natural, hábitos, missões, foco, revisão semanal, salvamento local em disco e **integração nativa com o Google Agenda**.

## Download e Instalação (Releases prontos)

Baixe o instalador correspondente na aba **[Releases](https://github.com/Biwb21/gamelife-rpg/releases)**:

### Arch Linux / CachyOS / Manjaro / EndeavourOS (`.pkg.tar.zst`)
Baixe o arquivo `gamelife-rpg-*.pkg.tar.zst` e instale com o `pacman` (ele já instala o `webkit2gtk-4.1` e adiciona o ícone ao menu):

```bash
sudo pacman -U gamelife-rpg-*.pkg.tar.zst
```

*(Para desinstalar depois: `sudo pacman -R gamelife-rpg` — seus dados salvos continuam intactos.)*

### Debian / Ubuntu / Linux Mint / Pop!_OS (`.deb`)
Baixe o arquivo `gamelife-rpg-tauri_*_amd64.deb` e instale com o `apt`:

```bash
sudo apt install ./gamelife-rpg-tauri_*_amd64.deb
```

### Qualquer Linux (`.AppImage` portátil)
Baixe o `.AppImage`, dê permissão de execução e abra:

```bash
chmod +x "Gamelife RPG_"*.AppImage
./"Gamelife RPG_"*.AppImage
```

---

## Compilar do código-fonte

No Arch/CachyOS:
```bash
sudo pacman -S rust webkit2gtk-4.1
cargo run --release
```

No Debian/Ubuntu:
```bash
sudo apt install libwebkit2gtk-4.1-dev libssl-dev librsvg2-dev build-essential
cargo run --release
```

## Como conectar o Google Agenda (lembretes no celular)

1. Acesse [console.cloud.google.com](https://console.cloud.google.com/) e ative a **Google Calendar API**.
2. Em **Google Auth Platform → Credenciais**, crie um **ID do cliente OAuth** do tipo **App para computador (Desktop app)**.
3. No **Gamelife RPG → Cofre & Dados → Google Agenda**, cole o **Client ID** e o **Client Secret** e clique em **Conectar Google Agenda**.

## Onde ficam salvos os seus dados

- **Campanha:** `~/.local/share/gamelife-rpg-tauri/state.json`
- **Configuração/tokens Google Agenda:** `~/.local/share/gamelife-rpg-tauri/gcal_config.json`

### Dica para computadores mais antigos (Debian / Ubuntu)
- Prefira instalar o pacote **`.deb`** em vez do `.AppImage` (usa o WebKitGTK e os drivers gráficos nativos do sistema).
- No app, clique no ícone **⚡ (Modo Leve)** no rodapé da barra lateral para desativar animações e economizar CPU/GPU.
- Se o `.AppImage` ainda parecer lento na GPU, rode via terminal:
  ```bash
  WEBKIT_DISABLE_DMABUF_RENDERER=1 ./Gamelife-RPG_*.AppImage
  ```
