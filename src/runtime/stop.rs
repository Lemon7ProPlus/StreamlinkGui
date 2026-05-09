// src/runtim/stop.rs

use tokio::sync::mpsc::UnboundedSender;
use tokio::net::windows::named_pipe::ClientOptions;
use tokio::io::AsyncWriteExt;

use crate::core::action::Action;

pub fn spawn(
    tx: UnboundedSender<Action>,
){
    tokio::spawn(async move {
        let pipe_name = r"\\.\pipe\mpvsocket";

        if let Ok(mut pipe) = ClientOptions::new().open(pipe_name) {
            let cmd = b"{ \"command\": [\"quit\"] }\n";
            let _ = pipe.write_all(cmd).await;
            let _ = pipe.flush().await;
        }

        let _ = tx.send(Action::PlayerStopped);

    });
}