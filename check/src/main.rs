use anyhow::{anyhow, Result};
use gpiod::{Chip, Edge, EdgeDetect, Options};
fn main() -> Result<()> {
    let chip = Chip::new("gpiochip0")?;
    let mut input1 = chip.request_lines(
        Options::input([5])
            .edge(EdgeDetect::Both)
            .consumer("detecting rising"),
    )?;
    let mut input2 = chip.request_lines(Options::input([6]).edge(EdgeDetect::Disable))?;
    // let mut another_buttom = chip.request_lines(Options::input([26]).edge(EdgeDetect::Falling))?;
    loop {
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
                                println!("{read_val}")
                            }
                            is_rising = true;
                        }
                        Edge::Falling => (),
                    }
                }
            }
            Edge::Rising => (),
        }
    }
    // Ok(())
}
