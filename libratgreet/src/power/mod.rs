use std::{process::Stdio, sync::Arc};

use tokio::{process::Command, sync::RwLock};

use crate::{Greeter, Mode, event::Event, model::power_item::Power, strings};

/// A power action.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum PowerOption {
    /// Shut down.
    #[default]
    Shutdown,
    /// Reboot.
    Reboot,
}

/// Sends the command for `option` to the loop to run.
pub async fn power(greeter: &mut Greeter, option: PowerOption) {
    let command = match greeter
        .powers
        .options
        .iter()
        .find(|opt| opt.action == option)
    {
        None => None,

        Some(Power {
            command: Some(args),
            ..
        }) => {
            let command = match greeter.power_setsid {
                true => {
                    let mut command = Command::new("setsid");
                    command.args(args.split_whitespace());
                    command
                }

                false => {
                    let mut args = args.split_whitespace();

                    let mut command = Command::new(args.next().unwrap_or_default());
                    command.args(args);
                    command
                }
            };

            Some(command)
        }

        Some(_) => {
            let mut command = Command::new("shutdown");

            match option {
                PowerOption::Shutdown => command.arg("-h"),
                PowerOption::Reboot => command.arg("-r"),
            };

            command.arg("now");

            Some(command)
        }
    };

    if let Some(mut command) = command {
        command.stdin(Stdio::null());
        command.stdout(Stdio::null());
        command.stderr(Stdio::null());

        if let Some(ref sender) = greeter.events {
            let _ = sender.send(Event::PowerCommand(command)).await;
        }
    }
}

/// What the screen does after a power command.
pub enum PowerPostAction {
    /// Nothing.
    Noop,
    /// Clear it and leave: the machine is going down.
    ClearScreen,
}

/// Runs `command`, showing the processing panel meanwhile.
pub async fn run(greeter: &Arc<RwLock<Greeter>>, mut command: Command) -> PowerPostAction {
    tracing::info!("executing power command: {:?}", command);

    greeter.write().await.mode = Mode::Processing;

    let message = match command.output().await {
        Ok(result) => match (result.status, result.stderr) {
            (status, _) if status.success() => None,
            (status, output) => {
                let status = format!("{} {status}", strings::get("command_exited"));
                let output = String::from_utf8(output).unwrap_or_default();

                Some(format!("{status}\n{output}"))
            }
        },

        Err(err) => Some(format!(
            "{} ({}): {err}",
            strings::get("command_failed"),
            command.as_std().get_program().to_string_lossy()
        )),
    };

    tracing::info!("power command exited with: {:?}", message);

    let mode = greeter.read().await.previous_mode;

    let mut greeter = greeter.write().await;

    if message.is_none() {
        PowerPostAction::ClearScreen
    } else {
        greeter.mode = mode;
        greeter.message = message;

        PowerPostAction::Noop
    }
}

#[cfg(test)]
mod tests;
