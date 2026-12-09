//! Aurora Core - estado e lógica da sessão (testável sem Qt).
//! Fronteira: QML exibe estado; Rust valida/comanda.

use serde::{Deserialize, Serialize};

pub mod ffi;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AutonomousState {
    Repouso,
    Ouvindo,
    Processando,
    AguardandoAprovacao,
    Executando,
    Falando,
    Falha,
}

impl AutonomousState {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Repouso => "Repouso",
            Self::Ouvindo => "Ouvindo",
            Self::Processando => "Processando",
            Self::AguardandoAprovacao => "Aguardando aprovação",
            Self::Executando => "Executando",
            Self::Falando => "Falando",
            Self::Falha => "Falha",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ServiceStatus {
    Unknown,
    Checking,
    Ok,
    Unavailable(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceCheckResult {
    pub status: ServiceStatus,
    pub message: String,
}

/// Comando tipado vindo da UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiCommand {
    FocusDockItem(String),
    TriggerLauncher,
    CheckServices,
    AutonomousEvent(AutonomousEvent),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AutonomousEvent {
    Wake,
    AudioInput,
    ProcessDone,
    ApprovalNeeded,
    Approved,
    SpeechStart,
    SpeechEnd,
    Error,
    Reset,
}

/// Modelo de estado exposto à UI (observável pela ponte).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuroraState {
    pub active_dock_item: String,
    pub launcher_focused: bool,
    pub launcher_reflex_running: bool,
    pub autonomous: AutonomousState,
    pub service_status: ServiceStatus,
    pub service_message: String,
    pub reduced_motion: bool,
    pub panel_visible: bool,
}

impl Default for AuroraState {
    fn default() -> Self {
        Self {
            active_dock_item: "launcher".to_string(),
            launcher_focused: false,
            launcher_reflex_running: false,
            autonomous: AutonomousState::Repouso,
            service_status: ServiceStatus::Unknown,
            service_message: "Nenhuma verificação realizada.".to_string(),
            reduced_motion: false,
            panel_visible: true,
        }
    }
}

pub struct AuroraCore {
    state: AuroraState,
}

impl AuroraCore {
    pub fn new() -> Self {
        Self { state: AuroraState::default() }
    }

    pub fn state(&self) -> &AuroraState {
        &self.state
    }

    pub fn set_reduced_motion(&mut self, enabled: bool) {
        self.state.reduced_motion = enabled;
        if enabled {
            self.state.launcher_reflex_running = false;
        }
    }

    pub fn set_panel_visible(&mut self, visible: bool) {
        self.state.panel_visible = visible;
        if !visible {
            // pausa animações quando invisível
            self.state.launcher_reflex_running = false;
        }
    }

    /// Aplica comando tipado. Retorna descrição de efeito para a UI/log.
    pub fn apply(&mut self, cmd: UiCommand) -> String {
        match cmd {
            UiCommand::FocusDockItem(item) => {
                let was_launcher = self.state.launcher_focused;
                self.state.active_dock_item = item.clone();
                self.state.launcher_focused = item == "launcher";
                // Reflexo laranja percorre a borda interna uma vez ao receber foco.
                self.state.launcher_reflex_running = self.state.launcher_focused
                    && !was_launcher
                    && !self.state.reduced_motion
                    && self.state.panel_visible;
                format!("dock.focus={item}")
            }
            UiCommand::TriggerLauncher => {
                self.state.active_dock_item = "launcher".to_string();
                self.state.launcher_focused = true;
                self.state.launcher_reflex_running = !self.state.reduced_motion && self.state.panel_visible;
                "launcher.triggered".to_string()
            }
            UiCommand::CheckServices => {
                self.state.service_status = ServiceStatus::Checking;
                self.state.service_message = "Verificando serviços...".to_string();
                "service.check.requested".to_string()
            }
            UiCommand::AutonomousEvent(ev) => self.apply_autonomous(ev),
        }
    }

    /// Finaliza reflexo (chamado pela UI após animação de uma volta).
    pub fn finish_launcher_reflex(&mut self) {
        self.state.launcher_reflex_running = false;
    }

    /// Recebe resultado do serviço (do Rust/service client real ou demo).
    pub fn apply_service_result(&mut self, result: ServiceCheckResult) {
        self.state.service_status = result.status;
        self.state.service_message = result.message;
    }

    fn apply_autonomous(&mut self, ev: AutonomousEvent) -> String {
        use AutonomousEvent::*;
        use AutonomousState::*;
        let next = match (&self.state.autonomous, &ev) {
            (_, Reset) => Repouso,
            (_, Error) => Falha,
            (Repouso, Wake) => Ouvindo,
            (Ouvindo, AudioInput) => Processando,
            (Processando, ProcessDone) => Falando,
            (Processando, ApprovalNeeded) => AguardandoAprovacao,
            (AguardandoAprovacao, Approved) => Executando,
            (Executando, ProcessDone) => Falando,
            (Executando, SpeechStart) => Falando,
            (Falando, SpeechEnd) => Repouso,
            // transições tolerantes para demo
            (Repouso, AudioInput) => Ouvindo,
            (Ouvindo, ProcessDone) => Processando,
            _ => self.state.autonomous,
        };
        self.state.autonomous = next;
        format!("autonomous.{:?}->{:?}", ev, next)
    }
}

impl Default for AuroraCore {
    fn default() -> Self { Self::new() }
}

/// Fonte de demonstração explicitamente identificada (host/protótipo).
pub fn demo_check_services() -> ServiceCheckResult {
    ServiceCheckResult {
        status: ServiceStatus::Ok,
        message: "DEMO: init=ok, rdk-ai-gateway=ok, rdk-ai-core=ok (service.status real pendente no guest)".to_string(),
    }
}

/// Tenta obter status real via contrato `service.status`.
/// Ordem: arquivo JSON (RDK_SERVICE_STATUS_FILE ou /run/rdk/service.status.json) -> fallback DEMO explícito.
pub fn check_services() -> ServiceCheckResult {
    let path = std::env::var("RDK_SERVICE_STATUS_FILE")
        .unwrap_or_else(|_| "/run/rdk/service.status.json".to_string());
    if let Ok(body) = std::fs::read_to_string(&path) {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&body) {
            let status = match v.get("status").and_then(|s| s.as_str()).unwrap_or("unknown") {
                "ok" => ServiceStatus::Ok,
                "unavailable" => ServiceStatus::Unavailable(v.get("message").and_then(|m| m.as_str()).unwrap_or("indisponível").to_string()),
                "checking" => ServiceStatus::Checking,
                _ => ServiceStatus::Unknown,
            };
            let message = v.get("message").and_then(|m| m.as_str()).unwrap_or("service.status").to_string();
            return ServiceCheckResult { status, message: format!("service.status: {message}") };
        }
        return ServiceCheckResult {
            status: ServiceStatus::Unavailable("JSON inválido em service.status".to_string()),
            message: format!("service.status: falha ao parsear {path}"),
        };
    }
    demo_check_services()
}

/// Ponte simples JSON (para C++/Qt bridge ou CLI). Entrada: comando tipado JSON. Saída: estado JSON.
pub fn apply_json(core: &mut AuroraCore, cmd_json: &str) -> Result<String, String> {
    let cmd: UiCommand = serde_json::from_str(cmd_json).map_err(|e| e.to_string())?;
    let effect = core.apply(cmd);
    let out = serde_json::json!({
        "effect": effect,
        "state": core.state(),
    });
    serde_json::to_string(&out).map_err(|e| e.to_string())
}

/// Fluxo completo: "Verificar serviços" -> Rust -> resultado.
/// Usa service.status real (arquivo/contrato) quando disponível; fallback DEMO explícito.
pub fn check_services_flow(core: &mut AuroraCore) -> String {
    let _ = core.apply(UiCommand::CheckServices);
    let result = check_services();
    core.apply_service_result(result);
    serde_json::to_string(core.state()).unwrap_or_else(|_| "{}".into())
}

/// Alias compatível para protótipo.
pub fn demo_check_services_flow(core: &mut AuroraCore) -> String {
    check_services_flow(core)
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launcher_reflex_runs_once_on_focus() {
        let mut c = AuroraCore::new();
        let r = c.apply(UiCommand::FocusDockItem("launcher".into()));
        assert!(r.contains("launcher"));
        assert!(c.state().launcher_focused);
        assert!(c.state().launcher_reflex_running);
        c.finish_launcher_reflex();
        assert!(!c.state().launcher_reflex_running);
        // refocus same item should not restart
        c.apply(UiCommand::FocusDockItem("launcher".into()));
        assert!(!c.state().launcher_reflex_running);
    }

    #[test]
    fn reduced_motion_disables_reflex() {
        let mut c = AuroraCore::new();
        c.set_reduced_motion(true);
        c.apply(UiCommand::TriggerLauncher);
        assert!(!c.state().launcher_reflex_running);
    }

    #[test]
    fn service_check_transitions() {
        let mut c = AuroraCore::new();
        c.apply(UiCommand::CheckServices);
        assert_eq!(c.state().service_status, ServiceStatus::Checking);
        c.apply_service_result(demo_check_services());
        assert_eq!(c.state().service_status, ServiceStatus::Ok);
        assert!(c.state().service_message.contains("DEMO"));
    }

    #[test]
    fn autonomous_state_machine() {
        let mut c = AuroraCore::new();
        assert_eq!(c.state().autonomous, AutonomousState::Repouso);
        c.apply(UiCommand::AutonomousEvent(AutonomousEvent::Wake));
        assert_eq!(c.state().autonomous, AutonomousState::Ouvindo);
        c.apply(UiCommand::AutonomousEvent(AutonomousEvent::AudioInput));
        assert_eq!(c.state().autonomous, AutonomousState::Processando);
        c.apply(UiCommand::AutonomousEvent(AutonomousEvent::ApprovalNeeded));
        assert_eq!(c.state().autonomous, AutonomousState::AguardandoAprovacao);
        c.apply(UiCommand::AutonomousEvent(AutonomousEvent::Approved));
        assert_eq!(c.state().autonomous, AutonomousState::Executando);
        c.apply(UiCommand::AutonomousEvent(AutonomousEvent::ProcessDone));
        assert_eq!(c.state().autonomous, AutonomousState::Falando);
        c.apply(UiCommand::AutonomousEvent(AutonomousEvent::SpeechEnd));
        assert_eq!(c.state().autonomous, AutonomousState::Repouso);
    }

    #[test]
    fn panel_invisible_pauses_animation() {
        let mut c = AuroraCore::new();
        c.apply(UiCommand::TriggerLauncher);
        assert!(c.state().launcher_reflex_running);
        c.set_panel_visible(false);
        assert!(!c.state().launcher_reflex_running);
    }

    #[test]
    fn service_status_real_file_overrides_demo() {
        let mut c = AuroraCore::new();
        let path = std::env::temp_dir().join("rdk_service_status_test.json");
        std::fs::write(&path, r#"{"status":"ok","message":"init=ok real"}"#).unwrap();
        std::env::set_var("RDK_SERVICE_STATUS_FILE", &path);
        c.apply(UiCommand::CheckServices);
        let result = check_services();
        c.apply_service_result(result);
        assert_eq!(c.state().service_status, ServiceStatus::Ok);
        assert!(c.state().service_message.contains("service.status:"));
        assert!(!c.state().service_message.contains("DEMO"));
        std::env::remove_var("RDK_SERVICE_STATUS_FILE");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn service_status_fallback_demo_when_missing() {
        let mut c = AuroraCore::new();
        std::env::set_var("RDK_SERVICE_STATUS_FILE", "/tmp/rdk-nope-missing.json");
        let result = check_services();
        c.apply_service_result(result);
        assert!(c.state().service_message.contains("DEMO"));
        std::env::remove_var("RDK_SERVICE_STATUS_FILE");
    }
}
