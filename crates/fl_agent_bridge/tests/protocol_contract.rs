use std::time::Duration;

use fl_agent_bridge::{
    AgentBridge, AgentEvent, BridgeState, ConfirmPolicy, FreefallEvent, TaskState,
    WebSocketTransport, decode_event, mem_pair,
};
use serde_json::json;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn agent_bridge_runs_real_loopback_session() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let brain = tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        let mut socket = tokio_tungstenite::accept_async(stream).await.unwrap();
        use futures_util::{SinkExt, StreamExt};
        let create = socket.next().await.unwrap().unwrap().into_text().unwrap();
        assert!(create.contains("session.create"));
        socket.send(tokio_tungstenite::tungstenite::Message::Text(r#"{"type":"session.created","id":"e1","session":"s1","ts":0,"data":{"session_id":"s1"}}"#.into())).await.unwrap();
        socket.send(tokio_tungstenite::tungstenite::Message::Text(r#"{"type":"computer.commands","id":"e2","session":"s1","ts":0,"data":{"task_id":"t1","commands":["echo"]}}"#.into())).await.unwrap();
        let results = socket.next().await.unwrap().unwrap().into_text().unwrap();
        assert!(results.contains("computer.command.results"));
    });
    let transport = WebSocketTransport::connect_loopback(address, Duration::from_secs(2))
        .await
        .unwrap();
    let mut bridge = AgentBridge::with_transport(transport);
    bridge.start().unwrap();
    assert_eq!(
        bridge.poll(Duration::from_secs(2)).unwrap(),
        Some(AgentEvent::SessionReady {
            session_id: "s1".into()
        })
    );
    assert_eq!(
        bridge.poll(Duration::from_secs(2)).unwrap(),
        Some(AgentEvent::PlanReady {
            task_id: "t1".into(),
            commands: vec!["echo".into()]
        })
    );
    brain.await.unwrap();
}

#[tokio::test]
async fn websocket_transport_rejects_non_loopback_url() {
    let result =
        WebSocketTransport::connect_url("ws://192.0.2.1:8765/v1/session", Duration::from_millis(1))
            .await;
    let error = match result {
        Ok(_) => panic!("non-loopback URL must be rejected"),
        Err(error) => error,
    };
    assert!(error.to_string().contains("loopback"));
}
#[test]
fn stop_closes_transport_and_late_commands_are_not_processed() {
    let (bridge_side, mut brain_side) = mem_pair();
    let mut bridge = AgentBridge::with_transport(bridge_side);
    bridge.start().unwrap();
    brain_side.recv(Duration::from_millis(10)).unwrap();
    brain_side.send_text(r#"{"type":"session.created","id":"e1","session":"s1","ts":0,"data":{"session_id":"s1"}}"#.into()).unwrap();
    bridge.poll(Duration::from_millis(10)).unwrap();
    bridge.stop("user").unwrap();

    assert!(brain_side.send_text(r#"{"type":"computer.commands","id":"e2","session":"s1","ts":0,"data":{"task_id":"late","commands":["echo"]}}"#.into()).is_err());
    assert_eq!(bridge.state(), BridgeState::Stopped);
}

#[test]
fn bridge_pump_completes_handshake_over_transport() {
    let (bridge_side, mut brain_side) = mem_pair();
    let mut bridge = AgentBridge::with_transport(bridge_side);
    bridge.start().unwrap();
    assert!(
        brain_side
            .recv(Duration::from_millis(10))
            .unwrap()
            .unwrap()
            .contains("session.create")
    );
    brain_side.send_text(r#"{"type":"session.created","id":"e1","session":"s1","ts":0,"data":{"session_id":"s1"}}"#.into()).unwrap();

    assert_eq!(
        bridge.poll(Duration::from_millis(10)).unwrap(),
        Some(AgentEvent::SessionReady {
            session_id: "s1".into()
        })
    );
    let _bridge_side = bridge.into_transport().unwrap();
}

#[test]
fn bridge_pump_maps_commands_and_sends_dry_run_result() {
    let (bridge_side, mut brain_side) = mem_pair();
    let mut bridge = AgentBridge::with_transport(bridge_side);
    bridge.start().unwrap();
    brain_side.recv(Duration::from_millis(10)).unwrap();
    brain_side
        .send_text(r#"{"type":"session.created","id":"e1","session":"s1","ts":0,"data":{"session_id":"s1"}}"#.into())
        .unwrap();
    bridge.poll(Duration::from_millis(10)).unwrap();
    brain_side
        .send_text(
            r#"{"type":"computer.commands","id":"e2","session":"s1","ts":0,"data":{"task_id":"t1","commands":["echo"]}}"#.into(),
        )
        .unwrap();

    assert_eq!(
        bridge.poll(Duration::from_millis(10)).unwrap(),
        Some(AgentEvent::PlanReady {
            task_id: "t1".into(),
            commands: vec!["echo".into()]
        })
    );
    assert!(
        brain_side
            .recv(Duration::from_millis(10))
            .unwrap()
            .unwrap()
            .contains("computer.command.results")
    );
}
#[test]
fn memory_transport_preserves_order_and_close() {
    let (mut left, mut right) = mem_pair();
    left.send_text(
        r#"{"type":"session.created","id":"e1","session":"s1","ts":0,"data":{"session_id":"s1"}}"#
            .into(),
    )
    .unwrap();
    left.send_text(
        r#"{"type":"computer.commands","id":"e2","session":"s1","ts":0,"data":{"task_id":"t1","commands":["echo"]}}"#.into(),
    )
    .unwrap();
    assert_eq!(
        right.recv(Duration::from_millis(10)).unwrap().unwrap(),
        r#"{"type":"session.created","id":"e1","session":"s1","ts":0,"data":{"session_id":"s1"}}"#
    );
    assert_eq!(
        right.recv(Duration::from_millis(10)).unwrap().unwrap(),
        r#"{"type":"computer.commands","id":"e2","session":"s1","ts":0,"data":{"task_id":"t1","commands":["echo"]}}"#
    );
    left.close();
    assert!(right.recv(Duration::from_millis(10)).unwrap().is_none());
}

#[test]
fn memory_transport_reports_idle_timeout() {
    let (_left, mut right) = mem_pair();

    assert!(right.recv(Duration::from_millis(1)).is_err());
}
#[test]
fn decodes_session_created_envelope() {
    let event = decode_event(&json!({
        "type": "session.created",
        "id": "event-1",
        "session": "session-1",
        "ts": 1.5,
        "data": {"session_id": "session-1"}
    }))
    .expect("valid session.created should decode");

    assert_eq!(
        event,
        FreefallEvent::SessionCreated {
            session_id: "session-1".into()
        }
    );
}

#[test]
fn rejects_unknown_envelope_fields() {
    let error = decode_event(&json!({
        "type": "session.created",
        "id": "event-1",
        "session": "session-1",
        "ts": 1.5,
        "data": {"session_id": "session-1"},
        "extra": true
    }))
    .expect_err("unknown envelope field must be rejected");

    assert!(error.to_string().contains("unknown field"));
}

#[test]
fn rejects_unknown_payload_fields() {
    let error = decode_event(&json!({
        "type": "confirm.request",
        "id": "event-1",
        "session": "session-1",
        "ts": 1.5,
        "data": {"confirm_id": "confirm-1", "cmd_id": "cmd-1", "extra": true}
    }))
    .expect_err("unknown payload field must be rejected");

    assert!(error.to_string().contains("unknown field"));
}

#[test]
fn rejects_client_to_brain_event_at_bridge_input() {
    let error = decode_event(&json!({
        "type": "input.text.append",
        "id": "event-1",
        "session": "session-1",
        "ts": 1.5,
        "data": {"text": "hello"}
    }))
    .expect_err("client-to-brain event must not be accepted as brain input");

    assert!(error.to_string().contains("direction"));
}
#[test]
fn task_updated_maps_wire_state_to_agent_event() {
    let event = decode_event(&json!({
        "type": "task.updated",
        "id": "event-1",
        "session": "session-1",
        "ts": 1.5,
        "data": {"task_id": "task-1", "state": "active", "title": "Demo"}
    }))
    .expect("task.updated should decode");

    assert_eq!(
        event,
        FreefallEvent::TaskUpdated {
            task_id: "task-1".into(),
            state: TaskState::Active,
            title: "Demo".into()
        }
    );
}

#[test]
fn unknown_task_state_is_rejected() {
    let error = decode_event(&json!({
        "type": "task.updated",
        "id": "event-1",
        "session": "session-1",
        "ts": 1.5,
        "data": {"task_id": "task-1", "state": "running", "title": "Demo"}
    }))
    .expect_err("unknown task state must be rejected");

    assert!(error.to_string().contains("invalid envelope"));
}

#[test]
fn confirm_request_over_transport_is_denied() {
    let (bridge_side, mut brain_side) = mem_pair();
    let mut bridge = AgentBridge::with_transport(bridge_side);
    bridge.start().unwrap();
    brain_side.recv(Duration::from_millis(10)).unwrap();
    brain_side.send_text(r#"{"type":"session.created","id":"e1","session":"s1","ts":0,"data":{"session_id":"s1"}}"#.into()).unwrap();
    bridge.poll(Duration::from_millis(10)).unwrap();
    brain_side.send_text(r#"{"type":"confirm.request","id":"e2","session":"s1","ts":0,"data":{"confirm_id":"c1","cmd_id":"cmd1"}}"#.into()).unwrap();

    assert_eq!(
        bridge.poll(Duration::from_millis(10)).unwrap(),
        Some(AgentEvent::ConfirmationDenied {
            confirm_id: "c1".into()
        })
    );
    assert!(
        brain_side
            .recv(Duration::from_millis(10))
            .unwrap()
            .unwrap()
            .contains("\"approved\":false")
    );
}
#[test]
fn bridge_reports_handshake_timeout() {
    let (bridge_side, _brain_side) = mem_pair();
    let mut bridge = AgentBridge::with_transport(bridge_side);
    bridge.start().unwrap();

    assert_eq!(
        bridge.poll(Duration::from_millis(1)),
        Err(fl_agent_bridge::BridgeError::Timeout)
    );
    assert_eq!(bridge.state(), BridgeState::Starting);
}

#[test]
fn bridge_reports_malformed_event() {
    let (bridge_side, mut brain_side) = mem_pair();
    let mut bridge = AgentBridge::with_transport(bridge_side);
    bridge.start().unwrap();
    brain_side.send_text("not-json".into()).unwrap();

    assert_eq!(
        bridge.poll(Duration::from_millis(10)),
        Err(fl_agent_bridge::BridgeError::Protocol)
    );
}

#[test]
fn bridge_reports_peer_close_and_stops() {
    let (bridge_side, mut brain_side) = mem_pair();
    let mut bridge = AgentBridge::with_transport(bridge_side);
    bridge.start().unwrap();
    brain_side.close();

    assert_eq!(
        bridge.poll(Duration::from_millis(10)),
        Err(fl_agent_bridge::BridgeError::Disconnected)
    );
    assert_eq!(bridge.state(), BridgeState::Stopped);
}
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
