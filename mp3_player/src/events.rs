use anyhow::Result;
use gpiod::{Edge, Input, Lines};
// fn get_spin_event() -> Result<()> {
//     let chip = Chip::new("gpiochip0")?;
//     let mut input1 = chip.request_lines(
//         Options::input([5])
//             .edge(EdgeDetect::Both)
//             .consumer("detecting rising"),
//     )?;
//     let mut input2 = chip.request_lines(Options::input([6]).edge(EdgeDetect::Disable))?;
//     // let mut another_buttom = chip.request_lines(Options::input([26]).edge(EdgeDetect::Falling))?;
//     loop {
//         let event = input1.read_event()?;
//         match event.edge {
//             Edge::Falling => {
//                 let read_val = input2.get_values([false])?[0];
//                 //check signal
//                 let mut is_rising = false;
//                 while !is_rising {
//                     match input1.read_event()?.edge {
//                         Edge::Rising => {
//                             if read_val != input2.get_values([false])?[0] {
//                                 println!("{read_val}")
//                             }
//                             is_rising = true;
//                         }
//                         Edge::Falling => (),
//                     }
//                 }
//             }
//             Edge::Rising => (),
//         }
//     }
//     // Ok(())
// }
#[derive(Debug)]
#[repr(isize)]
// constructed with transmute
#[allow(dead_code)]
pub enum EventSpin {
    Up = 0,
    Down,
}
pub enum EventPress {
    Pressed,
    Released,
}
pub enum Event {
    Spin(EventSpin),
    Press(EventPress),
}
/// let mut input1 = chip.request_lines(
///     Options::input([5])
///         .edge(EdgeDetect::Both)
///         .consumer("detecting rising"),
/// )?;
/// let mut input2 = chip.request_lines(Options::input([6]).edge(EdgeDetect::Disable))?;
pub fn get_spin_event(input1: &mut Lines<Input>, input2: &Lines<Input>) -> Result<EventSpin> {
    let event = input1.read_event()?;
    match event.edge {
        Edge::Falling => {
            let read_val = input2.get_values([false])?[0];
            //check signal
            let mut is_rising = false;
            while !is_rising {
                match input1.read_event()?.edge {
                    Edge::Rising => {
                        if read_val != input2.get_values([false])?[0] {
                            return Ok(unsafe {
                                std::mem::transmute::<isize, EventSpin>(read_val as isize)
                            });
                        }
                        is_rising = true;
                    }
                    Edge::Falling => unreachable!(),
                }
            }
        }
        Edge::Rising => (),
    }
    unreachable!()
}
