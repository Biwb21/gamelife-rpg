# Gamelife RPG (Rust + Tauri v2)

Versão **Rust + Tauri v2** (`v0.3.0`) do **Gamelife RPG**: interface com barra lateral fixa, 10 abas separadas, tela de boas-vindas com importação/recorte circular de imagem de avatar, salvamento automático direto em disco pelo backend Rust e **integração nativa com o Google Agenda** para lembretes de tarefas no celular.

## Pré-requisitos no CachyOS / Arch Linux

```bash
sudo pacman -S webkit2gtk-4.1
```

## Como executar (sem Node.js)

Na raiz da pasta `gamelife-rpg-tauri`, rode:

```bash
cargo run --release
```

## Como instalar no menu do CachyOS / KDE Plasma

```bash
chmod +x linux/install-linux.sh
./linux/install-linux.sh
```

## Como conectar o Google Agenda (lembretes de tarefas no celular)

Na primeira vez, você cria um cliente OAuth pessoal gratuito (leva ~5 minutos):

1. Acesse [console.cloud.google.com](https://console.cloud.google.com/) e crie um projeto novo (ex.: `Gamelife RPG`).
2. Em **APIs e serviços → Biblioteca**, pesquise por **Google Calendar API** e clique em **Ativar**.
3. Em **Google Auth Platform → Público-alvo (ou Tela de permissão OAuth)**, escolha **Externo**, informe seu e-mail e adicione o seu próprio e-mail em **Usuários de teste**.
4. Em **Credenciais → Criar credenciais → ID do cliente OAuth**, escolha **App para computador (Desktop app)** e clique em **Criar**.
5. Copie o **Client ID** e o **Client Secret**, abra o **Gamelife RPG → Cofre & Dados → Google Agenda**, cole as credenciais e clique em **Conectar Google Agenda**.

Pronto! Todas as suas tarefas abertas que tenham **data e horário** passam a aparecer na sua Google Agenda com lembrete nativo no celular (mesmo com o PC desligado). Ao concluir ou apagar uma tarefa, o evento de lembrete é removido automaticamente.

## Onde ficam salvos os seus dados

- **Campanha:** `~/.local/share/gamelife-rpg-tauri/state.json`
- **Credenciais/tokens Google Agenda:** `~/.local/share/gamelife-rpg-tauri/gcal_config.json` (mantido separado para nunca vazar em backups `.json` exportados)
