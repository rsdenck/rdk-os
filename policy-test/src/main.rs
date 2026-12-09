//! Teste M014/M015: Policy Engine e Tool Broker

use rdk_ai_core::policy::{
    ExecutionSupervisor, Operation, PolicyAction, PolicyEffect, PolicyEngine, PolicySubject,
    ToolBroker,
};

fn main() {
    println!("=== Teste M014/M015: Policy Engine e Tool Broker ===");

    let mut engine = PolicyEngine::default();
    let mut broker = ToolBroker::new();
    let mut supervisor = ExecutionSupervisor::new();

    // Teste 1: restart com admin
    let op1 = Operation::ServiceRestart { pid: 123 };
    let eval1 = engine.evaluate(&op1);
    assert!(eval1.allowed, "Teste 1 falha: esperado permitido");
    let d1 = broker.evaluate_operation("admin".to_string(), op1.clone());
    assert!(d1.allowed, "Teste 1 falha: broker aprovar");

    // Teste 2: restart com usuario comum (negado)
    let op2 = Operation::ServiceRestart { pid: 123 };
    let _eval2 = engine.evaluate(&op2);
    // Enforce via broker: non-admin must be denied
    let d2 = broker.evaluate_operation("user".to_string(), op2.clone());
    assert!(!d2.allowed, "Teste 2 falha: broker negar");

    // Teste 3: AI query (any user)
    let op3 = Operation::AiQuery { provider: "openai".to_string(), model: "gpt-4o".to_string() };
    let eval3 = engine.evaluate(&op3);
    assert!(eval3.allowed, "Teste 3 falha: esperado permitido");
    let d3 = broker.evaluate_operation("any".to_string(), op3.clone());
    assert!(d3.allowed, "Teste 3 falha: broker aprovar");

    // Teste 3: executar operação aprovada
    let op4 = Operation::ServiceRestart { pid: 456 };
    let result = supervisor.process_operation("admin".to_string(), op4.clone());
    match result {
        Ok(entry) => {
            assert_eq!(entry.status, "success", "Teste 4 falha: esperado success");
            println!("Teste 4: {} - {}", entry.status, entry.result);
        }
        Err(e) => panic!("Teste 4 falha: {}", e),
    }

    // Teste 4: historico e auditoria
    let history = supervisor.execution_history();
    assert_eq!(history.len(), 1, "Teste 5 falha: esperado 1 entrada");
    // broker used in tests 1-3 accumulated 3 audit entries; supervisor has its own broker
    let audit_supervisor = supervisor.broker.audit_log();
    assert_eq!(audit_supervisor.len(), 1, "Teste 5 falha: esperado 1 entrada auditoria no supervisor");

    // Teste 5: operacao negada nao executa
    let op7 = Operation::ServiceRestart { pid: 789 };
    let result2 = supervisor.process_operation("user".to_string(), op7.clone());
    match result2 {
        Err(e) => {
            assert!(e.contains("Negado"), "Teste 6 falha: esperado mensagem de negação");
            println!("Teste 6: corretamente negado - {}", e);
        }
        Ok(_) => panic!("Teste 6 falha: esperado erro"),
    }

    println!("\n=== Todos os testes M014/M015 passaram! ===");
}
