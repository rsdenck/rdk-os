//! Exemplo de teste para policy engine e tool broker (M014-M015)

use rdk_ai_core::{
    policy::{Operation, PolicyEngine, PolicyEffect, PolicySubject, PolicyAction},
    tool_broker::ToolBroker,
    execution_supervisor::ExecutionSupervisor,
};

#[tokio::main]
async fn main() {
    println!("=== Teste M014/M015: Policy Engine e Tool Broker ===");

    // 1. Criar engine e broker
    let mut engine = PolicyEngine::default();
    let mut broker = ToolBroker::new();
    let mut supervisor = ExecutionSupervisor::new();

    // 2. Teste 1: Operação de restart de serviço com usuário admin e serviço exited
    println!("\n--- Teste 1: Reiniciar serviço (admin + serviço exited) ---");
    let op1 = Operation::ServiceRestart { pid: 123 };
    let eval1 = engine.evaluate(&op1);
    println!("Engine avaliou: permitido={}, regra={}", eval1.allowed, eval1.rule_name);
    assert!(eval1.allowed, "Esperava permitido para admin com serviço exited");

    let decision1 = broker.evaluate_operation("admin_user".to_string(), op1.clone());
    println!("Broker decidiu: permitido={}", decision1.allowed);
    assert!(decision1.allowed, "Broker deveria aprovar");

    // 3. Teste 2: Operação de restart com usuário comum (sem permissão)
    println!("\n--- Teste 2: Reiniciar serviço (usuario comum - deveria ser negado) ---");
    let op2 = Operation::ServiceRestart { pid: 123 };
    let eval2 = engine.evaluate(&op2);
    println!("Engine avaliou: permitido={}", eval2.allowed);
    assert!(!eval2.allowed, "Esperava negado para usuario comum");

    let decision2 = broker.evaluate_operation("regular_user".to_string(), op2.clone());
    println!("Broker decidiu: permitido={}", decision2.allowed);
    assert!(!decision2.allowed, "Broker deveria negar");

    // 4. Teste 3: Consulta AI (qualquer usuário pode consultar)
    println!("\n--- Teste 3: Consultar AI (any user) ---");
    let op3 = Operation::AiQuery { provider: "openai".to_string(), model: "gpt-4o".to_string() };
    let eval3 = engine.evaluate(&op3);
    println!("Engine avaliou: permitido={}", eval3.allowed);
    assert!(eval3.allowed, "Esperava permitido para any user");

    let decision3 = broker.evaluate_operation("any_user".to_string(), op3.clone());
    println!("Broker decidiu: permitido={}", decision3.allowed);
    assert!(decision3.allowed, "Broker deveria aprovar consulta AI");

    // 4. Teste 4: Executar operação aprovada
    println!("\n--- Teste 4: Executar operação aprovada ---");
    let op4 = Operation::ServiceRestart { pid: 456 };
    let result = supervisor.process_operation("admin_user".to_string(), op4.clone());
    match result {
        Ok(entry) => {
            println!("Execução bem-sucedida: {} - {}", entry.status, entry.result);
            assert_eq!(entry.status, "success", "Esperava success");
        }
        Err(e) => {
            println!("Erro na execução: {}", e);
            panic!("Esperava success, got error: {}", e);
        }
    }

    // 5. Teste 5: Verificar histórico e auditoria
    println!("\n--- Teste 5: Verificar histórico e auditoria ---");
    let history = supervisor.execution_history();
    println!("Histórico tem {} entradas", history.len());
    assert_eq!(history.len(), 1, "Esperava 1 entrada no histórico");

    let audit = broker.audit_log();
    println!("Auditoria tem {} entradas", audit.len());
    assert_eq!(audit.len(), 1, "Esperava 1 entrada na auditoria");

    // 6. Teste 6: Verificar que operação negada não executa
    println!("\n--- Teste 6: Operação negada não executa ---");
    let op7 = Operation::ServiceRestart { pid: 789 };
    let result2 = supervisor.process_operation("regular_user".to_string(), op7.clone());
    match result2 {
        Err(e) => {
            println!("Corretamente negado: {}", e);
            assert!(e.contains("Negado"), "Esperava mensagem de negação");
        }
        Ok(_) => panic!("Esperava erro/negação, got success"),
    }

    println!("\n=== Todos os testes passaram! ===");
    println!("M014/M015: Policy Engine e Tool Broker funcionando corretamente");
}
