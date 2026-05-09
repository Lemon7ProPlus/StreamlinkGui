// src/app/applications.rs

use std::collections::VecDeque;

use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use crate::{core::{action::Action, reducer::reduce, state::AppState}, runtime::executor};

pub struct Application {
    pub state: AppState,
    queue: VecDeque<Action>,
    tx: UnboundedSender<Action>,
    rx: UnboundedReceiver<Action>,
}

impl Application {
    pub fn new() -> Self {
        let (tx, rx) = unbounded_channel();
        Self { 
            state: AppState::new(), 
            queue: VecDeque::new(), 
            tx, 
            rx,
        }
    }

    pub fn dispatch(
        &mut self,
        action: Action,
    ){
        self.queue.push_back(action);
    }

    pub fn update(&mut self) {
        while let Ok(action) =  self.rx.try_recv() {
                self.queue.push_back(action);
            }
        while let Some(action) = self.queue.pop_front() {
            let effects = reduce(&mut self.state, action);
            for effect in effects {
                executor::spawn(effect, self.tx.clone());
            }
        }
        
    }
}