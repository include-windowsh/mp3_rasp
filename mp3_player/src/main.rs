mod events;
mod utils;
use anyhow::Result;
use gpiod::{Chip, Edge, EdgeDetect, Options};
use slint::platform::{Key, WindowEvent};
use slint::{Model, ModelRc, StandardListViewItem, VecModel};
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::{mpsc, Arc};
use std::thread::{self, sleep};
use std::{rc::Rc, time::Duration};

use crate::events::{EventPress, EventSpin};
slint::include_modules!();

// fn main() -> Result<()> {
//     let recipe = Recipe::new()?;
//     recipe.on_button_pressed(|s: slint::SharedString| {
//         eprintln!("{}", s);
//     });
//     let images = Rc::new(VecModel::<(SharedString, SharedString)>::default());
//     recipe.set_images(images.clone().into());
//     let weak = recipe.as_weak();
//     std::thread::spawn(move || loop {
//         sleep(Duration::from_secs(1));
//         weak.upgrade_in_event_loop(move |handle| {
//             let datas = handle.get_images();
//             let datas = datas
//                 .as_any()
//                 .downcast_ref::<VecModel<(SharedString, SharedString)>>()
//                 .unwrap();

//             let num = datas.row_count();
//             datas.push((slint::format!("sa{}", num).into(), "asa".into()));
//             eprintln!("{}", num);
//         });
//     });
//     recipe.run()?;
//     Ok(())
// }
fn main() -> Result<()> {
    let entry = MainPoint::new()?;
    let window = entry.window();
    // active focus
    for event in vec![
        WindowEvent::KeyPressed {
            text: (9 as char).into(),
        },
        WindowEvent::KeyReleased {
            text: (9 as char).into(),
        },
    ] {
        window.try_dispatch_event(event)?;
    }
    entry.on_this_callback(|current| {
        println!("{}", current);
    });
    // init the list
    let list_model = Rc::new(VecModel::default());
    entry.set_list_items(ModelRc::from(list_model.clone()));
    // access the list
    let weak = entry.as_weak();
    std::thread::spawn(move || {
        let swap = Arc::new(AtomicI32::new(0));
        loop {
            let swap_cloned = swap.clone();
            sleep(Duration::from_secs(1));
            weak.upgrade_in_event_loop(move |handle| {
                println!("current_index: {}", handle.get_index());
                handle.set_index(swap_cloned.load(Ordering::Relaxed));
                // set list items
                let items = handle.get_list_items();
                let model = items
                    .as_any()
                    .downcast_ref::<VecModel<StandardListViewItem>>()
                    .expect("convert model error");
                model.push(StandardListViewItem::from("Good"));
            })
            .unwrap();
            next(swap.clone());
        }
    });
    #[cfg(feature = "releasing")]
    {
        // catch events
        let chip = Chip::new("gpiochip0")?;
        let mut input1 = chip.request_lines(
            Options::input([5])
                .edge(EdgeDetect::Rising)
                .consumer("spin detecting"),
        )?;
        let input2 = chip.request_lines(Options::input(&[6]).edge(EdgeDetect::Disable))?;
        let mut button = chip.request_lines(Options::input([26]).edge(EdgeDetect::Both))?;
        let (tx, rx) = mpsc::channel();
        // there are two threads to fetch the event
        let sender = tx.clone();
        thread::spawn(move || loop {
            let event = button.read_event().unwrap();
            match event.edge {
                Edge::Rising => sender.send(events::Event::Press(EventPress::Released)),
                Edge::Falling => sender.send(events::Event::Press(EventPress::Pressed)),
            }
            .unwrap();
        });
        // send the spin event
        thread::spawn(move || loop {
            let event = events::get_spin_event(&mut input1, &input2).unwrap();
            tx.send(events::Event::Spin(event)).unwrap();
        });
        // process the events
        let weak_process = entry.as_weak();
        thread::spawn(move || {
            let entry = weak_process.upgrade().unwrap();
            let window = entry.window();
            let (mut pressing, mut spinning) = (false, false);
            let cur = entry.get_index();
            for event in rx.iter() {
                match event {
                    events::Event::Press(EventPress::Pressed) => pressing = true,
                    events::Event::Press(EventPress::Released) => {
                        // if it's spinning just do nothing
                        if !spinning {
                            vec![
                                WindowEvent::KeyPressed {
                                    text: Key::Return.into(),
                                },
                                WindowEvent::KeyReleased {
                                    text: Key::Return.into(),
                                },
                            ]
                            .into_iter()
                            .map(move |x| window.try_dispatch_event(x))
                            .for_each(|err| err.unwrap());
                        }
                        (pressing, spinning) = (false, false)
                    }
                    events::Event::Spin(direc) if pressing => {
                        if let EventSpin::Up = direc {
                            entry.set_index(utils::next(cur))
                        } else {
                            entry.set_index(utils::prev(cur))
                        }
                    }
                    events::Event::Spin(direc) if !pressing => {
                        let event = match direc {
                            EventSpin::Up => Key::UpArrow,
                            EventSpin::Down => Key::DownArrow,
                        };
                        vec![
                            WindowEvent::KeyPressed { text: event.into() },
                            WindowEvent::KeyReleased { text: event.into() },
                        ]
                        .into_iter()
                        .map(move |x| window.try_dispatch_event(x))
                        .for_each(|err| err.unwrap());
                    }
                    events::Event::Spin(_) => unreachable!(),
                }
            }
            panic!("channel disconnected");
        });
    }
    entry.run()?;
    Ok(())
}
fn next(atomic: Arc<AtomicI32>) {
    let mut num = atomic.load(Ordering::Relaxed);
    num += 1;
    if num > utils::MAX_TAB {
        num = 0;
    }
    atomic.store(num, Ordering::Release);
}
