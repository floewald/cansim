use cansim_application::{MotorWorkspacePhase, MotorWorkspaceStatus, VirtualAutomationSnapshot};
use cansim_core::CanFrameForm;
use serde_json::{Value, json};

fn status(s: &MotorWorkspaceStatus) -> Value {
    json!({"raw_sequence":s.raw_sequence.to_string(),"at_ns":s.at_ns.to_string(),"target_ticks":s.target_ticks,"actual_ticks":s.actual_ticks,"enabled":s.enabled,"moving":s.moving,"rolling_counter":s.rolling_counter})
}

pub(crate) fn snapshot(instance: &str, snapshot: VirtualAutomationSnapshot) -> Value {
    let s = snapshot.state;
    let phase = match s.phase {
        MotorWorkspacePhase::Ready => "ready",
        MotorWorkspacePhase::Running => "running",
        MotorWorkspacePhase::Stopped => "stopped",
        MotorWorkspacePhase::Completed => "completed",
        MotorWorkspacePhase::Faulted => "faulted",
    };
    json!({
        "api_version":1,"mode":"virtual","profile":"motor-target-v1",
        "instance_id":snapshot.instance_id,"revision":snapshot.revision.to_string(),"has_workspace":true,
        "session_token":format!("{instance}:{}", snapshot.token),"name":s.name,"phase":phase,
        "clock":"session_virtual_nanoseconds","virtual_time_ns":s.virtual_time_ns.to_string(),
        "status_period_ms":s.status_period_ms,"cyclic_period_ms":s.cyclic_command.map(|c| c.period_ms),
        "actions":s.actions.iter().map(|a| json!({"id":a.id,"target_ticks":a.target_ticks})).collect::<Vec<_>>(),
        "requested_target_ticks":s.requested_target_ticks,"latest_status":s.latest_status.as_ref().map(status),
        "status_samples":s.status_samples.iter().map(status).collect::<Vec<_>>(),
        "transmitted_commands":s.transmitted_commands.to_string(),"admitted_inputs":s.admitted_commands,
        "total_observations":s.total_observations.to_string(),"omitted_observations":s.omitted_observations.to_string(),
        "observations":s.observations.iter().map(|raw| {
            let frame = raw.observation.frame();
            json!({"sequence":raw.sequence.to_string(),"at_ns":raw.at_ns.to_string(),
                "endpoint":raw.observation.endpoint().value().to_string(),
                "capture_point":"virtual_bus_monitor","identifier":frame.identifier().raw(),
                "extended":frame.identifier().is_extended(),"frame_form":match frame.form() {
                    CanFrameForm::ClassicData => "classic_data",
                    CanFrameForm::ClassicRemote => "classic_remote",
                    CanFrameForm::FdData => "fd_data",
                },
                "data":frame.payload().unwrap_or_default()})
        }).collect::<Vec<_>>(),
        "operation_receipts":snapshot.operations.iter().map(|r| json!({"sequence":r.sequence.to_string(),"operation":r.operation,"succeeded":r.succeeded,"at_ns":r.at_ns.to_string()})).collect::<Vec<_>>(),
        "total_operations":snapshot.total_operations.to_string(),"omitted_operations":snapshot.omitted_operations.to_string(),
        "fault":s.fault,"recording":"unavailable; in-memory history only",
        "limits":{"raw_window":64,"operation_receipts":64,"duration_ms":60000,"input_actions":256},
        "evidence":"Original virtual observations; display omission is not bus loss. Latest status may reference an evicted row. Model position is not measured hardware. No durable recording/audit."
    })
}
