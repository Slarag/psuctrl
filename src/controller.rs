slint::include_modules!();

use crate::list_serialports;
use crate::powersupplies::{Hcs33xx, PowerSupply, PsuLimits, PsuMeasurement, PsuMode, PsuPreset};
use slint::{ModelRc, SharedString, VecModel};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

enum Command {
    Connect(SharedString),
    Disconnect,
    SetVoltage(f32),
    SetCurrent(f32),
    SwitchOutput(bool),
}

enum Event {
    Connected(SharedString),
    Disconnected,
    Error(SharedString),
    Measurement(PsuMeasurement),
    Limits(PsuLimits),
    Preset(PsuPreset),
    OutputState(bool),
}

pub fn run_ui() {
    let ui = MainWindow::new().expect("GUI ERROR");
    let dialog = ErrorDialog::new().expect("GUI ERROR");
    let about_dialog = AboutDialog::new().expect("GUI ERROR");
    let weak_ui = ui.as_weak();
    let weak_dialog = dialog.as_weak();
    let weak_about = about_dialog.as_weak();
    let (command_tx, command_rx) = mpsc::channel::<Command>();
    let (event_tx, event_rx) = mpsc::channel::<Event>();

    thread::spawn(move || {
        let mut supply: Option<Box<dyn PowerSupply>> = None;

        loop {
            match command_rx.recv_timeout(Duration::from_millis(200)) {
                Ok(command) => match command {
                    Command::Connect(port_name) => {
                        // Disconnect if already connected
                        if !supply.is_some() {
                            supply = None;
                            let _ = event_tx.send(Event::Disconnected);
                        }

                        if port_name.is_empty() {
                            let _ = event_tx.send(
                                // Event::Error(e.to_string().into())
                                Event::Error("No port specified.".to_string().into()),
                            );
                            continue;
                        }

                        println!("Connecting to {}", port_name);
                        let _ = event_tx.send(Event::Connected(port_name.clone()));

                        match Hcs33xx::new(&port_name) {
                            Ok(mut psu) => {
                                let limits = psu.get_limits();
                                if let Ok(limits) = limits {
                                    supply = Some(Box::new(psu));
                                    let _ = event_tx.send(Event::Connected(port_name));
                                    let _ = event_tx.send(Event::Limits(limits));
                                } else {
                                    let _ = event_tx.send(Event::Error(
                                        "Could not connect PSU.".to_string().into(),
                                    ));
                                    let _ = event_tx.send(Event::Disconnected);
                                }
                            }
                            Err(_) => {
                                let _ = event_tx.send(Event::Error(
                                    "Could not connect PSU.".to_string().into(),
                                ));
                                let _ = event_tx.send(Event::Disconnected);
                            }
                        }
                    }

                    Command::Disconnect => {
                        println!("Disconnecting");
                        supply = None;
                        let _ = event_tx.send(Event::Disconnected);
                    }

                    Command::SetVoltage(voltage) => {
                        if let Some(ps) = supply.as_mut() {
                            match ps.get_limits() {
                                Ok(limits) => {
                                    if voltage < limits.min_voltage || voltage > limits.max_voltage
                                    {
                                        let _ = event_tx.send(Event::Error(
                                            "Voltage out of range.".to_string().into(),
                                        ));
                                    } else {
                                        if let Err(_e) = ps.set_preset_voltage(voltage) {
                                            let _ = event_tx.send(
                                                // Event::Error(e.to_string().into())
                                                Event::Error(
                                                    "Could not set voltage.".to_string().into(),
                                                ),
                                            );
                                            // Disconnect
                                            supply = None;
                                            let _ = event_tx.send(Event::Disconnected);
                                        }
                                    }
                                }
                                Err(_e) => {
                                    // let _ = event_tx.send(Event::Error(e.to_string().into()));
                                    let _ = event_tx.send(Event::Error(
                                        "Error reading limits.".to_string().into(),
                                    ));
                                    // Disconnect
                                    supply = None;
                                    let _ = event_tx.send(Event::Disconnected);
                                }
                            }
                        }
                    }

                    Command::SetCurrent(current) => {
                        if let Some(ps) = supply.as_mut() {
                            match ps.get_limits() {
                                Ok(limits) => {
                                    if current < limits.min_current || current > limits.max_current
                                    {
                                        let _ = event_tx.send(Event::Error(
                                            "Current out of range.".to_string().into(),
                                        ));
                                        // Disconnect
                                        supply = None;
                                        let _ = event_tx.send(Event::Disconnected);
                                    } else {
                                        if let Err(_e) = ps.set_preset_current(current) {
                                            let _ = event_tx.send(
                                                // Event::Error(e.to_string().into())
                                                Event::Error(
                                                    "Could not set current.".to_string().into(),
                                                ),
                                            );
                                            // Disconnect
                                            supply = None;
                                            let _ = event_tx.send(Event::Disconnected);
                                        }
                                    }
                                }
                                Err(_e) => {
                                    // let _ = event_tx.send(Event::Error(e.to_string().into()));
                                    let _ = event_tx.send(Event::Error(
                                        "Error while reading limits from PSU.".to_string().into(),
                                    ));
                                    // Disconnect
                                    supply = None;
                                    let _ = event_tx.send(Event::Disconnected);
                                }
                            }
                        }
                    }
                    Command::SwitchOutput(on) => {
                        if let Some(ps) = supply.as_mut() {
                            let result = match on {
                                true => ps.switch_on(),
                                false => ps.switch_off(),
                            };
                            match result {
                                Ok(_) => {
                                    let _ = event_tx.send(Event::OutputState(on));
                                },
                                Err(_) => {
                                    let _ = event_tx.send(Event::Error("Error while switching PSU.".to_string().into()));
                                    // Disconnect
                                    supply = None;
                                    let _ = event_tx.send(Event::Disconnected);
                                }
                            };
                            ()
                        }
                    }
                },
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    // Time to poll the power supply
                    if let Some(ps) = supply.as_mut() {
                        match (ps.measure(), ps.get_preset(), ps.is_on()) {
                            (Ok(measurement), Ok(preset), Ok(on)) => {
                                let _ = event_tx.send(Event::Measurement(measurement));
                                let _ = event_tx.send(Event::Preset(preset));
                                let _ = event_tx.send(Event::OutputState(on));
                            }
                            (Err(_), _, _) | (_, Err(_), _) | (_, _, Err(_)) => {
                                // let _ = event_tx.send(Event::Error(e.to_string().into()));
                                let _ = event_tx.send(Event::Error(
                                    "Error while reading from PSU.".to_string().into(),
                                ));
                                // Disconnect
                                supply = None;
                                let _ = event_tx.send(Event::Disconnected);
                            }
                        }
                    }
                }

                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    // GUI has been closed / sender dropped
                    break;
                }
            }
        }
    });

    let weak_ui_cloned = weak_ui.clone();
    let weak_dialog_cloned = weak_dialog.clone();
    thread::spawn(move || {
        while let Ok(event) = event_rx.recv() {
            let weak_ui_cloned = weak_ui_cloned.clone();
            let weak_dialog_cloned = weak_dialog_cloned.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = weak_ui_cloned.upgrade() {
                    match event {
                        Event::Connected(port) => {
                            println!("Connected to {port}");
                            ui.set_is_connected(true);
                        }

                        Event::Disconnected => {
                            ui.set_is_connected(false);
                        }

                        Event::Error(error) => {
                            eprintln!("{error}");
                            if let Some(dialog) = weak_dialog_cloned.upgrade() {
                                dialog.set_message(error.into());
                                dialog.show().unwrap();

                                // dialog.window().show_modal(
                                //     slint::WindowModality::Window(main.window())
                                // )?;
                            }
                        }

                        Event::Measurement(measurement) => {
                            ui.set_actual_voltage(measurement.voltage);
                            ui.set_actual_current(measurement.current);
                            let mode_str = match measurement.mode {
                                PsuMode::ConstantVoltage => "Constant Voltage",
                                PsuMode::ConstantCurrent => "Constant Current",
                            };
                            ui.set_mode(SharedString::from(mode_str));
                        }

                        Event::Preset(preset) => {
                            ui.set_preset_voltage(preset.voltage);
                            ui.set_preset_current(preset.current);
                        }
                        Event::Limits(limits) => {
                            ui.set_min_voltage(limits.min_voltage);
                            ui.set_max_voltage(limits.max_voltage);
                            ui.set_min_current(limits.min_current);
                            ui.set_max_current(limits.max_current);
                        }
                        Event::OutputState(state) => {
                            ui.set_is_output_on(state);
                        }
                    }
                }
            });
        }
    });

    // main_window.set_serialports(ModelRc::new(VecModel::from(list_serialports()));
    ui.set_available_serialports(ModelRc::new(VecModel::from(list_serialports())));
    // main_window.on_refresh_serialports(|| {
    //     ModelRc::new(VecModel::from(list_serialports()))
    // });
    // let weak_main_window = ui.as_weak();

    ui.on_refresh_serialports(move || {
        // if weak_main_window.upgrade() {
        ModelRc::new(VecModel::from(list_serialports()))
        // } else {
        //     ModelRc::new(VecModel::from(list_serialports()))
        // }
    });

    let tx_cloned = command_tx.clone();
    ui.on_connect(move |port_name| {
        let _ = tx_cloned.send(Command::Connect(port_name));
    });

    let tx_cloned = command_tx.clone();
    ui.on_disconnect(move || {
        let _ = tx_cloned.send(Command::Disconnect);
    });

    let tx_cloned = command_tx.clone();
    ui.on_set_voltage(move |voltage| {
        let _ = tx_cloned.send(Command::SetVoltage(voltage));
    });

    let tx_cloned = command_tx.clone();
    ui.on_set_current(move |current| {
        let _ = tx_cloned.send(Command::SetCurrent(current));
    });

    let tx_cloned = command_tx.clone();
    ui.on_set_output(move |mode| {
        let _ = tx_cloned.send(Command::SwitchOutput(mode));
    });

    let weak_dialog_cloned = weak_dialog.clone();
    dialog.on_ok_clicked(move || {
        if let Some(d) = weak_dialog_cloned.upgrade() {
            let _ = d.hide();
        }
    });

    let weak_about_cloned = weak_about.clone();
    ui.on_show_about(move || {
        if let Some(about_dialog) = weak_about_cloned.upgrade() {
            about_dialog.show().unwrap();
        }
    });

    let weak_about_cloned = weak_about.clone();
    about_dialog.on_ok_clicked(move || {
        if let Some(d) = weak_about_cloned.upgrade() {
            let _ = d.hide();
        }
    });

    ui.run().expect("GUI ERROR")
}
