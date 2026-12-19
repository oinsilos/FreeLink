use fl_agent_bridge::{AgentBridge, AgentEvent, BridgeState, ConfirmPolicy, FreefallEvent};

#[test]
fn defaults_to_dry_run_and_deny() {
    let bridge = AgentBridge::default();

    assert_eq!(bridge.state(), BridgeState::Stopped);
    assert_eq!(bridge.mode(), "dry-run");
    assert_eq!(bridge.confirm_policy(), ConfirmPolicy::Deny);
}

#[test]
fn start_emits_session_create_and_accepts_session_created() {
    let mut bridge = AgentBridge::default();

    let outbound = bridge.start().expect("start should succeed");
    assert_eq!(bridge.state(), BridgeState::Starting);
    assert_eq!(outbound.kind, "session.create");
    assert_eq!(outbound.data["mode"], "dry-run");

    let event = bridge
        .handle(FreefallEvent::SessionCreated {
            session_id: "session-1".into(),
        })
        .expect("session.created should be accepted");
    assert_eq!(bridge.state(), BridgeState::Ready);
    assert_eq!(
        event,
        Some(AgentEvent::SessionReady {
            session_id: "session-1".into()
        })
    );
}

#[test]
fn dry_run_commands_produce_plan_and_results_without_execution() {
    let mut bridge = ready_bridge();

    let event = bridge
        .handle(FreefallEvent::Commands {
            task_id: "task-1".into(),
            commands: vec!["echo hello".into()],
        })
        .expect("commands should be mapped");

    assert_eq!(
        event,
        Some(AgentEvent::PlanReady {
            task_id: "task-1".into(),
            commands: vec!["echo hello".into()]
        })
    );
    assert_eq!(
        bridge.take_outbound().unwrap().kind,
        "computer.command.results"
    );
    assert_eq!(bridge.executed_commands(), 0);
}

#[test]
fn confirm_requests_are_denied_without_execution() {
    let mut bridge = ready_bridge();

    let event = bridge
        .handle(FreefallEvent::ConfirmRequest {
            confirm_id: "confirm-1".into(),
            command_id: "cmd-1".into(),
        })
        .expect("confirm request should be denied");

    assert_eq!(
        event,
        Some(AgentEvent::ConfirmationDenied {
            confirm_id: "confirm-1".into()
        })
    );
    let reply = bridge.take_outbound().unwrap();
    assert_eq!(reply.kind, "confirm.reply");
    assert_eq!(reply.data["approved"], false);
    assert_eq!(bridge.executed_commands(), 0);
}

#[test]
fn stop_is_idempotent_and_rejects_late_commands() {
    let mut bridge = ready_bridge();

    bridge.stop("user").expect("first stop should succeed");
    bridge
        .stop("user")
        .expect("repeat stop should be idempotent");
    assert_eq!(bridge.state(), BridgeState::Stopped);
    assert_eq!(
        bridge.handle(FreefallEvent::Commands {
            task_id: "late".into(),
            commands: vec!["x".into()]
        }),
        Ok(None)
    );
    assert_eq!(bridge.take_outbound().unwrap().kind, "computer.input.nack");
}

#[test]
fn cancel_blocks_late_commands() {
    let mut bridge = ready_bridge();

    bridge.cancel("task-1").expect("cancel should succeed");
    assert_eq!(
        bridge.handle(FreefallEvent::Commands {
            task_id: "task-1".into(),
            commands: vec!["late".into()]
        }),
        Ok(None)
    );
    assert_eq!(bridge.executed_commands(), 0);
}

fn ready_bridge() -> AgentBridge {
    let mut bridge = AgentBridge::default();
    bridge.start().unwrap();
    bridge
        .handle(FreefallEvent::SessionCreated {
            session_id: "session-1".into(),
        })
        .unwrap();
    bridge
}
