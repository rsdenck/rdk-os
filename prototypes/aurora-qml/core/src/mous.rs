//! MOUS session policy and the host adapters used by the Aurora prototype.

use crate::{read_kernel_status, AutonomousState, KernelStatusResult, NetworkStatus};
use serde::{Deserialize, Serialize};
use std::{
    io::{Read, Write},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

const MAX_TRANSCRIPT: usize = 2048;
const SESSION_TIMEOUT: Duration = Duration::from_secs(30);
const ERROR_TIMEOUT: Duration = Duration::from_secs(3);

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub enum VoiceEvent {
    Activate,
    Keyword(String),
    Transcript(String),
    Levels { input: u16, output: u16 },
    Cancel,
    Tick,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
pub enum VoicePanel {
    #[default]
    None,
    Performance,
    Network,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct VoiceState {
    pub state: AutonomousState,
    pub input_level: f32,
    pub output_level: f32,
    pub diagnostic: String,
    #[serde(default)]
    pub panel: VoicePanel,
    #[serde(default)]
    pub network_status: NetworkStatus,
    #[serde(default)]
    pub pinned_right: bool,
}

impl Default for VoiceState {
    fn default() -> Self {
        Self {
            state: AutonomousState::Repouso,
            input_level: 0.0,
            output_level: 0.0,
            diagnostic: String::new(),
            panel: VoicePanel::None,
            network_status: NetworkStatus::Unknown,
            pinned_right: false,
        }
    }
}

enum Job {
    Capture(Child),
    Speak(Child),
}

impl Job {
    fn child(&mut self) -> &mut Child {
        match self {
            Self::Capture(child) | Self::Speak(child) => child,
        }
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        let _ = self.child().kill();
        let _ = self.child().wait();
    }
}

#[derive(Default)]
pub struct VoiceSession {
    view: VoiceState,
    deadline: Option<Instant>,
    context: Option<KernelStatusResult>,
    job: Option<Job>,
    pending: Option<Intent>,
}

#[derive(Debug, PartialEq, Eq)]
enum Intent {
    Status,
    Performance,
    Network,
    PinRight,
    Cancel,
    Close,
    Unsupported,
}

fn command_text(text: &str) -> Option<&str> {
    let text = text.trim();
    let i = text
        .find(|c: char| !c.is_alphanumeric())
        .unwrap_or(text.len());
    text[..i].eq_ignore_ascii_case("mous").then(|| {
        text[i..].trim_start_matches(|c: char| c.is_whitespace() || matches!(c, ',' | ':'))
    })
}

fn intent(text: &str) -> Intent {
    let normalized = command_text(text)
        .unwrap_or(text)
        .trim()
        .trim_end_matches(['.', '?', '!'])
        .to_lowercase();
    match normalized.as_str() {
        "verifique os serviços" | "status do sistema" | "estado do sistema" => Intent::Status,
        "mostre o consumo de cpu e memória" | "consumo de cpu e memória" => Intent::Performance,
        "e a rede" | "estado da rede" | "agora veja minha internet" | "veja minha internet" => {
            Intent::Network
        }
        "fique no canto direito" => Intent::PinRight,
        "cancelar" => Intent::Cancel,
        "encerrar" => Intent::Close,
        _ => Intent::Unsupported,
    }
}

impl VoiceSession {
    pub fn update(&mut self, event: VoiceEvent) -> VoiceState {
        use AutonomousState::*;
        match event {
            VoiceEvent::Activate if matches!(self.view.state, Repouso | Falha) => {
                self.stop();
                self.capture();
            }
            VoiceEvent::Keyword(text)
                if self.view.state == Repouso
                    && std::env::var("RDK_MOUS_KEYWORD").as_deref() == Ok("1")
                    && std::env::var_os("RDK_MOUS_TRANSCRIBER").is_some() =>
            {
                if let Some(tail) = command_text(&text) {
                    if tail.is_empty() {
                        self.capture();
                    } else {
                        self.transition(Ouvindo, SESSION_TIMEOUT);
                        self.transcript(tail);
                    }
                }
            }
            VoiceEvent::Transcript(text) if self.view.state == Ouvindo => self.transcript(&text),
            VoiceEvent::Levels { input, output } => {
                let level = |n: u16| f32::from(n.min(1000)) / 1000.0;
                if self.view.state == Ouvindo {
                    self.view.input_level = level(input);
                }
                if self.view.state == Falando {
                    self.view.output_level = level(output);
                }
            }
            VoiceEvent::Cancel => self.stop(),
            VoiceEvent::Tick => self.tick(),
            _ => {}
        }
        self.view.clone()
    }

    fn transition(&mut self, state: AutonomousState, timeout: Duration) {
        self.view.state = state;
        self.view.input_level = 0.0;
        self.view.output_level = 0.0;
        self.deadline = Some(Instant::now() + timeout);
    }

    fn stop(&mut self) {
        *self = Self::default();
    }

    fn error(&mut self, diagnostic: &str) {
        self.job = None;
        self.view.diagnostic = diagnostic.into();
        self.transition(AutonomousState::Falha, ERROR_TIMEOUT);
    }

    fn capture(&mut self) {
        let Some(adapter) = std::env::var_os("RDK_MOUS_TRANSCRIBER") else {
            self.error("Captura de voz indisponível. Configure o adaptador de transcrição.");
            return;
        };
        match Command::new(adapter)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
        {
            Ok(child) => {
                self.job = Some(Job::Capture(child));
                self.transition(AutonomousState::Ouvindo, SESSION_TIMEOUT);
            }
            Err(_) => self.error("Não foi possível iniciar o adaptador de transcrição."),
        }
    }

    fn transcript(&mut self, text: &str) {
        self.job = None;
        if text.is_empty() || text.len() > MAX_TRANSCRIPT {
            self.error("Transcrição vazia ou fora do limite.");
            return;
        }
        let action = intent(text);
        if matches!(action, Intent::Close | Intent::Cancel) {
            self.stop();
            return;
        }
        self.view.diagnostic.clear();
        self.pending = Some(action);
        self.transition(AutonomousState::Processando, SESSION_TIMEOUT);
    }

    fn execute(&mut self, action: Intent) {
        let response = match action {
            Intent::Status => {
                self.view.panel = VoicePanel::None;
                let snapshot = read_kernel_status();
                let response = snapshot.kernel_message.clone();
                self.context = Some(snapshot);
                response
            }
            Intent::Performance => {
                self.view.panel = VoicePanel::Performance;
                "O monitor foi aberto. O convidado ainda não publica medições de CPU e memória."
                    .into()
            }
            Intent::Network => {
                self.view.panel = VoicePanel::Network;
                let snapshot = self.context.get_or_insert_with(read_kernel_status);
                self.view.network_status = snapshot.network_status;
                match self.view.network_status {
                    NetworkStatus::Ipv4Configured => {
                        "O convidado recebeu um endereço IPv4 por DHCP."
                    }
                    NetworkStatus::VirtioReady => {
                        "A interface VirtIO está ativa, sem concessão IPv4."
                    }
                    NetworkStatus::Unknown => "O snapshot do kernel não contém dados de rede.",
                }
                .into()
            }
            Intent::PinRight => {
                self.view.pinned_right = true;
                "Vou ficar no canto direito durante esta conversa.".into()
            }
            Intent::Unsupported => {
                "Essa ação não está autorizada ou o serviço não está integrado nesta sessão.".into()
            }
            Intent::Close | Intent::Cancel => return,
        };
        self.speak(&response);
    }

    fn speak(&mut self, response: &str) {
        let mut command = if let Some(adapter) = std::env::var_os("RDK_MOUS_SPEAKER") {
            Command::new(adapter)
        } else {
            let mut command = Command::new("espeak-ng");
            command.args(["-v", "pt-br", "--stdin"]);
            command
        };
        let child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        let Ok(child) = child else {
            self.error("Síntese de voz indisponível.");
            return;
        };
        let mut job = Job::Speak(child);
        if let Some(mut stdin) = job.child().stdin.take() {
            // Bounded write into an initially empty pipe.
            let limit = response.floor_char_boundary(MAX_TRANSCRIPT);
            if stdin.write_all(response[..limit].as_bytes()).is_ok() {
                self.job = Some(job);
                self.transition(AutonomousState::Falando, SESSION_TIMEOUT);
                return;
            }
        }
        self.error("O adaptador de voz recusou a resposta.");
    }

    fn tick(&mut self) {
        if self.deadline.is_some_and(|until| Instant::now() >= until) {
            self.stop();
            return;
        }
        if self.view.state == AutonomousState::Processando {
            self.transition(AutonomousState::Executando, SESSION_TIMEOUT);
            return;
        }
        if let Some(action) = self.pending.take() {
            self.execute(action);
            return;
        }
        let Some(job) = self.job.as_mut() else { return };
        let status = match job.child().try_wait() {
            Ok(None) => return,
            Ok(Some(status)) => status,
            Err(_) => {
                self.error("Falha ao consultar o adaptador de voz.");
                return;
            }
        };
        let Some(mut job) = self.job.take() else {
            return;
        };
        if !status.success() {
            self.error("O adaptador de voz terminou com erro.");
            return;
        }
        match &mut job {
            Job::Capture(child) => {
                let mut text = String::new();
                let result = child.stdout.take().map(|out| {
                    out.take((MAX_TRANSCRIPT + 1) as u64)
                        .read_to_string(&mut text)
                });
                if matches!(result, Some(Ok(_))) && text.len() <= MAX_TRANSCRIPT {
                    self.transcript(text.trim());
                } else {
                    self.error("O adaptador retornou uma transcrição inválida.");
                }
            }
            Job::Speak(_) => self.capture(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyword_preserves_the_command_and_requires_word_boundary() {
        assert_eq!(
            command_text("MOUS, verifique os serviços"),
            Some("verifique os serviços")
        );
        assert_eq!(command_text("MOUSinho, encerrar"), None);
        assert_eq!(intent("MOUS, cancelar"), Intent::Cancel);
        assert_eq!(intent("MOUS, e a rede?"), Intent::Network);
    }

    #[test]
    fn blocks_external_actions_and_audio_feedback() {
        assert_eq!(intent("MOUS, agora envie um e-mail"), Intent::Unsupported);
        let mut session = VoiceSession::default();
        session.transition(AutonomousState::Falando, SESSION_TIMEOUT);
        let voice = session.update(VoiceEvent::Transcript("encerrar".into()));
        assert_eq!(voice.state, AutonomousState::Falando);
        let voice = session.update(VoiceEvent::Levels {
            input: 1000,
            output: 1500,
        });
        assert_eq!(voice.input_level, 0.0);
        assert_eq!(voice.output_level, 1.0);
        assert_eq!(
            session.update(VoiceEvent::Cancel).state,
            AutonomousState::Repouso
        );
    }

    #[test]
    fn navigation_commands_and_session_reset() {
        assert_eq!(
            intent("MOUS, mostre o consumo de CPU e memória"),
            Intent::Performance
        );
        assert_eq!(intent("agora veja minha internet"), Intent::Network);
        assert_eq!(intent("MOUS, fique no canto direito"), Intent::PinRight);

        let mut session = VoiceSession::default();
        session.view.panel = VoicePanel::Network;
        session.view.pinned_right = true;
        let view = session.update(VoiceEvent::Cancel);
        assert_eq!(view.panel, VoicePanel::None);
        assert!(!view.pinned_right);
    }

    #[test]
    fn expires_the_session() {
        let mut session = VoiceSession::default();
        session.transition(AutonomousState::Ouvindo, Duration::ZERO);
        assert_eq!(
            session.update(VoiceEvent::Tick).state,
            AutonomousState::Repouso
        );
    }
}
