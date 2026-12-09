use aurora_core::{apply_json, demo_check_services_flow, AuroraCore, UiCommand};

fn main() {
    let mut core = AuroraCore::new();

    // 1) foco no launcher (dock reage)
    let out = apply_json(&mut core, r#"{"FocusDockItem":"launcher"}"#).unwrap();
    println!("STEP1 launcher_focus={out}");

    // 2) acionar "Verificar serviços" (fluxo completo tipado)
    let _ = apply_json(&mut core, r#""CheckServices""#).unwrap();
    let final_state = demo_check_services_flow(&mut core);
    println!("STEP2 service_check_state={final_state}");

    // 3) evento AUTONOMOUS
    let _ = core.apply(UiCommand::AutonomousEvent(aurora_core::AutonomousEvent::Wake));
    println!("STEP3 autonomous={}", core.state().autonomous.label());
}
