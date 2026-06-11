use anyhow::Result;
use futures_util::StreamExt;
use tokio::process::Command;
use zbus::Connection;

#[zbus::proxy(
    interface = "org.freedesktop.UPower",
    default_service = "org.freedesktop.UPower",
    default_path = "/org/freedesktop/UPower"
)]
trait UPower {
    #[zbus(property)]
    fn on_battery(&self) -> zbus::Result<bool>;
}

async fn trigger_notification(on_battery: bool) {
    let message = if on_battery {
        "Charger Disconnected"
    } else {
        "Charger Connected"
    };

    let command_status = Command::new("notify-send")
        .arg("System Watchdog")
        .arg(message)
        .arg("-i")
        .arg("battery")
        .status()
        .await;

    match command_status {
        Ok(status) if status.success() => {}
        Ok(status) => eprintln!("Notification Failed with exit code {:?}", status.code()),
        Err(error) => eprintln!("notify-send failed: {}", error),
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    println!("Watchday Running...");

    let connection = Connection::system().await?;
    let proxy = UPowerProxy::new(&connection).await?;

    let mut stream = proxy.receive_on_battery_changed().await;

    while let Some(signal) = stream.next().await {
        if let Ok(on_battery) = signal.get().await {
            tokio::spawn(async move {
                trigger_notification(on_battery).await;
            });
        }
    }

    Ok(())
}
