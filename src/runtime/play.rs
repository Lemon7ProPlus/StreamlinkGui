// src/app/play.rs

use tokio::{process::Command, sync::mpsc::UnboundedSender};

use crate::core::action::Action;

const PLAYER: &str = "mpv";

pub fn spawn(
    stream_url: String,
    tx: UnboundedSender<Action>,
){
    tokio::spawn(async move {
        let mut cmd = Command::new(PLAYER);
        
        cmd.arg(stream_url);
        cmd.arg("--no-terminal");
        cmd.arg("--force-window=yes");
        cmd.arg(r"--input-ipc-server=\\.\pipe\mpvsocket");

            let mut child = cmd.spawn().unwrap();

            let _ = tx.send(Action::PlayerStarted);

            let _ = child.wait().await;

            let _ = tx.send(Action::PlayerStopped);

    });
}