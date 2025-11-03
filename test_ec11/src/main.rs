use std::time::Duration;

use ec11::EventHandle;
fn main() {
    let mut handle = EventHandle::default().unwrap();
    loop {
        let event = handle.input0.read_event().unwrap();
        println!("{:#?}", event);
        let signal = handle.input1.get_values([Some(false)]).unwrap()[0];
        if handle
            .check_signal(Duration::from_micros(100), signal.unwrap())
            .unwrap()
        {
            println!("Signal good");
        } else {
            println!("Signal bad")
        }
    }
}
