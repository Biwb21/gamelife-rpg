# Política de Privacidade — Gamelife RPG

**Última atualização:** 28 de novembro de 2026

O **Gamelife RPG** é um aplicativo desktop local de organização pessoal desenvolvido em Rust + Tauri.

## 1. Quais dados o aplicativo acessa
Quando você opta por conectar sua conta Google, o aplicativo solicita exclusivamente o escopo **`https://www.googleapis.com/auth/calendar.events`** da API do Google Agenda.

## 2. Para que esses dados são usados
A permissão é usada exclusivamente para:
- Criar eventos na sua Google Agenda para tarefas abertas que possuam data e horário cadastrados por você no Gamelife RPG, configurando um lembrete nativo no seu dispositivo.
- Atualizar eventos já criados quando você altera o título, a data, o horário ou a duração da tarefa.
- Remover eventos criados pelo aplicativo quando você conclui, exclui ou remove o horário de uma tarefa.

## 3. Armazenamento e compartilhamento
- **100% local:** Todos os seus dados de campanha (`state.json`) e credenciais/tokens de acesso (`gcal_config.json`) ficam armazenados exclusivamente no disco local do seu computador.
- **Zero servidores externos:** O Gamelife RPG não possui servidor próprio, não coleta telemetria, não exibe anúncios e não envia, vende ou compartilha seus dados com terceiros.
- A única comunicação externa ocorre diretamente entre o seu computador e as APIs oficiais do Google (`oauth2.googleapis.com` e `www.googleapis.com`) quando você utiliza a sincronização com o Google Agenda.

## 4. Como revogar o acesso
Você pode desconectar sua conta a qualquer momento em **Cofre & Dados → Google Agenda → Desconectar** dentro do aplicativo, ou revogar o acesso diretamente nas configurações de segurança da sua Conta Google.

## 5. Contato
Para dúvidas sobre privacidade ou uso do aplicativo, entre em contato pelo e-mail: `m.gabrielsilva.m18@gmail.com`.
