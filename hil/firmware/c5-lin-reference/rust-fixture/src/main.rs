use cansim_lin::{LinFact, LinUnconditionalBehavior};
fn main() {
    let mut fixture = LinUnconditionalBehavior::bundled_demo();
    let [header, response] = fixture.dispatch_due(fixture.next_due().unwrap()).unwrap();
    if let (LinFact::Header { protected_id, .. }, LinFact::Response { payload, checksum, .. }) = (header.fact, response.fact) {
        print!("{:02x}", protected_id.byte());
        for byte in payload { print!(" {byte:02x}"); }
        println!(" {checksum:02x}");
    } else { panic!("unexpected fixture facts"); }
}
