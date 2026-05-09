// src/runtime/ready.rs

// src/runtim/stop.rs

use tokio::sync::mpsc::UnboundedSender;

use crate::core::action::Action;

pub fn spawn(
    generation: u64,
    tx: UnboundedSender<Action>,
){
    tokio::spawn(async move {
        
        tokio::time::sleep(std::time::Duration::from_secs(3)).await;

        let _ = tx.send(Action::ReadyStatus{
            generation,
        });
    });
}