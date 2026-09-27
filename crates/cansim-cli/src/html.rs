//! Self-contained HTML rendering for the first read-only visual trace checkpoint.

use std::fmt::Write;

use cansim_application::{MotorDemoRawFrameForm, MotorDemoReport, MotorDemoTraceKind};

use super::{format_milliseconds, format_payload, format_seconds};

/// Renders a self-contained, dependency-free visual workbench snapshot for `motor-v1`.
///
/// Its small embedded script only filters already-rendered virtual evidence. It
/// is not a desktop shell, simulation controller, recorder, or live control
/// panel: it makes no network request or physical-bus operation.
#[must_use]
pub fn render_motor_demo_html(report: &MotorDemoReport) -> String {
    let state = report.final_state();
    let status_rows: Vec<_> = report
        .trace_rows()
        .iter()
        .filter_map(|row| match row.kind() {
            MotorDemoTraceKind::Status(status) => Some((row, status)),
            MotorDemoTraceKind::Command(_) => None,
        })
        .collect();
    let position_percent = u32::from(state.position_ticks()) * 100 / 1_000;

    let mut output = String::new();
    output.push_str("<!doctype html>\n<html lang=\"en\">\n<head>\n");
    output.push_str("<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n");
    output.push_str("<title>Cansim virtual motor-v1 trace</title>\n");
    output.push_str("<style>\n");
    output.push_str("*{box-sizing:border-box}body{margin:0;background:#0c111b;color:#e5edf9;font:15px/1.45 system-ui,-apple-system,BlinkMacSystemFont,Segoe UI,sans-serif}main{max-width:1120px;margin:auto;padding:32px 24px 56px}.eyebrow{color:#71d1ff;font-weight:700;letter-spacing:.08em;text-transform:uppercase;font-size:.75rem}h1{margin:.25rem 0;font-size:2rem}h2{font-size:1.1rem;margin:0 0 12px}.subtle{color:#aebbd0;margin:0}.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(260px,1fr));gap:16px;margin:24px 0}.card{background:#151e2e;border:1px solid #273650;border-radius:12px;padding:18px;box-shadow:0 10px 35px #0003}.metric{font-size:1.75rem;font-weight:750;color:#f5f9ff}.topology{display:flex;align-items:center;gap:10px;flex-wrap:wrap}.node{border:1px solid #4e74a8;border-radius:8px;padding:10px 14px;background:#102947;min-width:150px}.bus{color:#92f0c5;font-weight:700;flex:1;text-align:center;min-width:100px}.track{height:12px;background:#0b1321;border-radius:999px;overflow:hidden;margin:12px 0}.fill{height:100%;background:linear-gradient(90deg,#42c6ff,#85e5a6)}svg{width:100%;height:auto;background:#0d1727;border-radius:8px}table{width:100%;border-collapse:collapse;font-variant-numeric:tabular-nums}th,td{text-align:left;padding:9px 10px;border-bottom:1px solid #273650;vertical-align:top}th{color:#9db4d5;font-size:.75rem;text-transform:uppercase;letter-spacing:.06em}code{color:#bfe7ff;white-space:nowrap}.scroll{overflow-x:auto}.badge{display:inline-block;border-radius:999px;padding:2px 8px;background:#203555;color:#bfe7ff;font-size:.8rem}.controls{display:flex;align-items:end;gap:14px;flex-wrap:wrap;margin:0 0 14px}.controls label{display:grid;gap:4px;color:#b9c9df;font-size:.85rem}.controls select,.controls input{accent-color:#63d7ff;color:#e5edf9;background:#0d1727;border:1px solid #49648a;border-radius:5px;padding:5px}.controls input{padding:0;min-width:220px}.trace-summary{color:#aebbd0;font-size:.9rem;margin:0 0 12px}.trace-row[hidden]{display:none}.trace-sample{transition:opacity .12s ease}footer{color:#9aacbf;font-size:.9rem;margin-top:22px}@media(max-width:600px){main{padding:22px 14px}h1{font-size:1.6rem}}\n");
    output.push_str("</style>\n</head>\n<body>\n<main>\n");
    output.push_str("<div class=\"eyebrow\">Virtual only · read-only workbench snapshot</div>\n");
    output.push_str("<h1>Cansim motor-v1 tracer</h1>\n");
    writeln!(
        output,
        "<p class=\"subtle\">Preset: {}. A deterministic motor ECU publishes CAN-FD status frames in one virtual second.</p>",
        html_escape(report.preset().description()),
    )
    .expect("writing to a String cannot fail");

    output.push_str("<section class=\"grid\">\n<div class=\"card\"><h2>Virtual network</h2><div class=\"topology\"><div class=\"node\"><strong>Controller</strong><br><small>Classic CAN · 0x100</small></div><div class=\"bus\">→ virtual CAN →</div><div class=\"node\"><strong>Motor ECU</strong><br><small>CAN FD status · 0x101</small></div></div></div>\n");
    writeln!(
        output,
        "<div class=\"card\"><h2>Final motor state</h2><div class=\"metric\">{} / 1000 ticks</div><div class=\"track\"><div class=\"fill\" style=\"width:{position_percent}%\"></div></div><span class=\"badge\">{:?}</span> <span class=\"badge\">moving={}</span><p class=\"subtle\">minimum end stop: {}; maximum end stop: {}</p></div>\n</section>",
        state.position_ticks(),
        state.direction(),
        state.moving(),
        state.at_min_end_stop(),
        state.at_max_end_stop(),
    )
    .expect("writing to a String cannot fail");

    output.push_str("<section class=\"card\"><h2>Position from CAN-FD status</h2>");
    output.push_str("<svg viewBox=\"0 0 640 200\" role=\"img\" aria-label=\"Motor position over virtual time\"><line x1=\"48\" y1=\"24\" x2=\"48\" y2=\"168\" stroke=\"#6f88aa\"/><line x1=\"48\" y1=\"168\" x2=\"610\" y2=\"168\" stroke=\"#6f88aa\"/><text x=\"12\" y=\"32\" fill=\"#aebbd0\" font-size=\"12\">1000</text><text x=\"27\" y=\"172\" fill=\"#aebbd0\" font-size=\"12\">0</text><text x=\"48\" y=\"190\" fill=\"#aebbd0\" font-size=\"12\">0 s</text><text x=\"578\" y=\"190\" fill=\"#aebbd0\" font-size=\"12\">1 s</text>");
    output.push_str("<polyline fill=\"none\" stroke=\"#63d7ff\" stroke-width=\"4\" stroke-linecap=\"round\" stroke-linejoin=\"round\" points=\"");
    for (row, status) in &status_rows {
        let x = 48 + row.at_nanos() * 562 / report.duration_nanos();
        let y = 168 - u64::from(status.position_ticks()) * 136 / 1_000;
        write!(output, "{x},{y} ").expect("writing to a String cannot fail");
    }
    output.push_str("\"/>");
    for (row, status) in &status_rows {
        let x = 48 + row.at_nanos() * 562 / report.duration_nanos();
        let y = 168 - u64::from(status.position_ticks()) * 136 / 1_000;
        write!(
            output,
            "<circle class=\"trace-sample\" data-trace-sample data-trace-time-ns=\"{}\" cx=\"{x}\" cy=\"{y}\" r=\"4\" fill=\"#bfe7ff\"/>",
            row.at_nanos(),
        )
        .expect("writing to a String cannot fail");
    }
    output.push_str("<line id=\"trace-cursor-line\" x1=\"610\" x2=\"610\" y1=\"24\" y2=\"168\" stroke=\"#85e5a6\" stroke-width=\"2\"/></svg>");
    writeln!(
        output,
        "<p class=\"subtle\">{} virtual; {} raw frame observations; no wall-clock time or hardware involved.</p></section>",
        html_escape(&format_seconds(report.duration_nanos())),
        report.trace_rows().len(),
    )
    .expect("writing to a String cannot fail");

    writeln!(
        output,
        "<section class=\"card\"><h2>Raw observed trace</h2><div class=\"controls\"><label>Frame form<select id=\"trace-form-filter\"><option value=\"all\">All frames</option><option value=\"classic\">Classic CAN</option><option value=\"fd\">CAN FD</option></select></label><label>Virtual time through <output id=\"trace-time-label\">{}</output><input id=\"trace-time-cursor\" type=\"range\" min=\"0\" max=\"{}\" value=\"{}\" step=\"100000000\"></label></div><p id=\"trace-projection-summary\" class=\"trace-summary\" aria-live=\"polite\"></p><div class=\"scroll\"><table><thead><tr><th>Virtual time</th><th>ID</th><th>Form</th><th>Payload</th><th>Decoded meaning</th></tr></thead><tbody>",
        html_escape(&format_milliseconds(report.duration_nanos())),
        report.duration_nanos(),
        report.duration_nanos(),
    )
    .expect("writing to a String cannot fail");
    for row in report.trace_rows() {
        let decoded = match row.kind() {
            MotorDemoTraceKind::Command(command) => format!(
                "enabled={}; direction={:?}; speed={} %",
                command.enabled(),
                command.direction(),
                command.speed_percent()
            ),
            MotorDemoTraceKind::Status(status) => format!(
                "position={}; moving={}; direction={:?}; speed={} %; counter={}",
                status.position_ticks(),
                status.moving(),
                status.direction(),
                status.speed_percent(),
                status.rolling_counter()
            ),
        };
        writeln!(
            output,
            "<tr class=\"trace-row\" data-trace-row data-trace-form=\"{}\" data-trace-time-ns=\"{}\"><td>{}</td><td><code>0x{:03x}</code></td><td>{}</td><td><code>{}</code></td><td>{}</td></tr>",
            frame_form_token(row.raw_form()),
            row.at_nanos(),
            html_escape(&format_milliseconds(row.at_nanos())),
            row.identifier(),
            frame_form_label(row.raw_form()),
            html_escape(&format_payload(row.raw_payload())),
            html_escape(&decoded),
        )
        .expect("writing to a String cannot fail");
    }
    output.push_str("</tbody></table></div></section>\n");
    write_trace_projection_script(&mut output, report.duration_nanos());
    output.push_str("<footer>Generated locally from Cansim's deterministic virtual motor report. This file is not a live control panel and cannot transmit to hardware.</footer>\n</main>\n</body>\n</html>\n");
    output
}

fn write_trace_projection_script(output: &mut String, duration_nanos: u64) {
    writeln!(
        output,
        "<script>(function(){{const formFilter=document.getElementById('trace-form-filter');const timeCursor=document.getElementById('trace-time-cursor');const timeLabel=document.getElementById('trace-time-label');const summary=document.getElementById('trace-projection-summary');const cursorLine=document.getElementById('trace-cursor-line');const totalRows=document.querySelectorAll('[data-trace-row]').length;const durationNanos={duration_nanos};function formatVirtualTime(nanos){{return (nanos/1000000).toFixed(3)+' ms';}}function refreshTraceProjection(){{const selectedForm=formFilter.value;const selectedTime=Number(timeCursor.value);let visible=0;document.querySelectorAll('[data-trace-row]').forEach((row)=>{{const matchesForm=selectedForm==='all'||row.dataset.traceForm===selectedForm;const isAtOrBeforeCursor=Number(row.dataset.traceTimeNs)<=selectedTime;const isVisible=matchesForm&&isAtOrBeforeCursor;row.hidden=!isVisible;if(isVisible){{visible+=1;}}}});document.querySelectorAll('[data-trace-sample]').forEach((sample)=>{{sample.style.opacity=Number(sample.dataset.traceTimeNs)<=selectedTime?'1':'0.14';}});const x=48+(selectedTime*562/durationNanos);cursorLine.setAttribute('x1',String(x));cursorLine.setAttribute('x2',String(x));timeLabel.textContent=formatVirtualTime(selectedTime);summary.textContent='Showing '+visible+' of '+totalRows+' observed frames through '+formatVirtualTime(selectedTime)+'.';}}formFilter.addEventListener('change',refreshTraceProjection);timeCursor.addEventListener('input',refreshTraceProjection);refreshTraceProjection();}})();</script>\n"
    )
    .expect("writing to a String cannot fail");
}

const fn frame_form_label(form: MotorDemoRawFrameForm) -> &'static str {
    match form {
        MotorDemoRawFrameForm::ClassicCanData => "Classic CAN",
        MotorDemoRawFrameForm::CanFdData => "CAN FD (16B)",
    }
}

const fn frame_form_token(form: MotorDemoRawFrameForm) -> &'static str {
    match form {
        MotorDemoRawFrameForm::ClassicCanData => "classic",
        MotorDemoRawFrameForm::CanFdData => "fd",
    }
}

fn html_escape(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            _ => escaped.push(character),
        }
    }
    escaped
}
